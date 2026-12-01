use super::{Workspace, test_package};

fn workspace(packages: Vec<super::Package>) -> Workspace {
    Workspace::from_packages(packages)
}

/// Build closure skips unbuilt packages and their dependencies.
///
/// `a` depends on `b` and `c`; only `b` can build, so the closure includes
/// `a`, `b`, and the buildable `d` reached through `b`, but not `c`.
#[test]
fn skips_unbuilt_packages() {
    let workspace = workspace(vec![
        test_package("a", &["build:self"], &["b", "c"]),
        test_package("b", &["build:self"], &["d"]),
        test_package("c", &[], &["d"]),
        test_package("d", &["build:self"], &[]),
    ]);
    assert_eq!(workspace.build_closure(0, "build:self"), vec![0, 1, 3]);
}

#[test]
fn stops_at_unbuildable_target() {
    let workspace = workspace(vec![
        test_package("a", &[], &["b"]),
        test_package("b", &["build:self"], &[]),
    ]);
    assert_eq!(workspace.build_closure(0, "build:self"), vec![0]);
}
