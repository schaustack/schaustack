use std::collections::{BTreeSet, VecDeque};
use std::error::Error;

use crate::workspace::Workspace;

#[derive(Debug)]
pub struct Plan {
    pub buildable: Vec<usize>,
    pub deps: Vec<Vec<usize>>,
    pub dependents: Vec<Vec<usize>>,
}

impl Plan {
    pub fn new(
        workspace: &Workspace,
        targets: &[usize],
        script: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let selected: BTreeSet<usize> = targets.iter().copied().collect();
        let buildable = selected
            .iter()
            .copied()
            .filter(|&index| workspace.packages[index].has_script(script))
            .collect::<Vec<_>>();
        let mut deps = vec![Vec::new(); workspace.packages.len()];
        let mut dependents = vec![Vec::new(); workspace.packages.len()];
        for &index in &buildable {
            for dependency in workspace.deps(index) {
                if selected.contains(&dependency)
                    && workspace.packages[dependency].has_script(script)
                {
                    deps[index].push(dependency);
                    dependents[dependency].push(index);
                }
            }
        }
        let plan = Self {
            buildable,
            deps,
            dependents,
        };
        plan.check_cycles(workspace)?;
        Ok(plan)
    }

    pub fn is_empty(&self) -> bool {
        self.buildable.is_empty()
    }

    fn check_cycles(&self, workspace: &Workspace) -> Result<(), Box<dyn Error>> {
        let mut indegree = self.deps.iter().map(Vec::len).collect::<Vec<_>>();
        let mut ready = self
            .buildable
            .iter()
            .copied()
            .filter(|&index| indegree[index] == 0)
            .collect::<VecDeque<_>>();
        let mut ordered = 0usize;
        while let Some(index) = ready.pop_front() {
            ordered += 1;
            for &dependent in &self.dependents[index] {
                indegree[dependent] -= 1;
                if indegree[dependent] == 0 {
                    ready.push_back(dependent);
                }
            }
        }
        if ordered == self.buildable.len() {
            return Ok(());
        }
        let cycle = self
            .buildable
            .iter()
            .filter(|&&index| indegree[index] > 0)
            .map(|&index| workspace.packages[index].name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        Err(std::io::Error::other(format!("dependency cycle among: {cycle}")).into())
    }
}

#[cfg(test)]
mod tests {
    use super::Plan;
    use crate::workspace::{Workspace, test_package};

    fn workspace(packages: Vec<crate::workspace::Package>) -> Workspace {
        Workspace::from_packages(packages)
    }

    #[test]
    fn builds_dependencies_before_dependents() {
        let workspace = workspace(vec![
            test_package("a", &["build:self"], &["b"]),
            test_package("b", &["build:self"], &[]),
        ]);
        let plan = Plan::new(&workspace, &[0, 1], "build:self").unwrap();
        assert_eq!(plan.deps[0], vec![1]);
        assert_eq!(plan.dependents[1], vec![0]);
    }

    #[test]
    fn rejects_dependency_cycles() {
        let workspace = workspace(vec![
            test_package("a", &["build:self"], &["b"]),
            test_package("b", &["build:self"], &["a"]),
        ]);
        let error = Plan::new(&workspace, &[0, 1], "build:self").unwrap_err();
        assert!(error.to_string().contains("dependency cycle"));
    }
}
