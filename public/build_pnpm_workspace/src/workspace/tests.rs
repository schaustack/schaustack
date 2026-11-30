use super::{Workspace, test_package};

fn workspace(packages: Vec<super::Package>) -> Workspace {
    Workspace::from_packages(packages)
}

#[test]
fn closure_skips_unbuilt_packages_and_their_deps() {
    let workspace = workspace(vec![
        test_package("a", &["build:self"], &["b", "c"]),
        test_package("b", &["build:self"], &["d"]),
        test_package("c", &[], &["d"]),
        test_package("d", &["build:self"], &[]),
    ]);
    assert_eq!(workspace.build_closure(0, "build:self"), vec![0, 1, 3]);
}

#[test]
fn closure_stops_at_non_buildable_target() {
    let workspace = workspace(vec![
        test_package("a", &[], &["b"]),
        test_package("b", &["build:self"], &[]),
    ]);
    assert_eq!(workspace.build_closure(0, "build:self"), vec![0]);
}
