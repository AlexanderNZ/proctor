//! The Java projects of the checked Java files (docs/design/java-draft.md, "Where the draft
//! cuts"). [`java_projects`] groups the source roots by the project folder that holds them,
//! and works out the base package of each project. [`JavaProject::part_of`] says which part of
//! a project holds a file: the draft makes one layer of each part.

use std::collections::{BTreeMap, BTreeSet};

/// The end of the path of a test root, the layout that Maven and Gradle make by default.
const TEST_ROOT_END: &str = "src/test/java/";

/// One Java project: the folder that holds the `src` folder of a source root, or the root
/// itself when no `src` folder is above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaProject {
    /// The project folder, as a prefix of the paths under it: empty for the top of the
    /// repository, else a path that ends in `/`, as `api/` for `api/src/main/java/`.
    pub folder: String,
    /// The roots of the project that are not test roots, in byte order. Each is a prefix of
    /// the paths under it, as in [`crate::java_imports::SourceRoots`].
    pub main_roots: Vec<String>,
    /// The roots of the project whose path ends in `src/test/java/`, in byte order.
    pub test_roots: Vec<String>,
    /// The base package: the longest common run of leading parts of the packages of the files
    /// of the main roots. An empty list is the unnamed package: the files share no first
    /// part. `None` when no file of a main root is left, as in a project with test roots only.
    pub base: Option<Vec<String>>,
}

impl JavaProject {
    /// The part of this project that holds a Java file of the root `root` whose package has the
    /// parts `package` (docs/design/java-draft.md, "Where the draft cuts"): the test root for a
    /// file of a test root, else the package directly under the base that holds the file, or the
    /// base itself for a file directly in it. `None` when `root` is no root of this project, or
    /// when the package is not the base or under it, as for a file that [`java_projects`] was
    /// not given.
    #[must_use]
    pub fn part_of(&self, root: &str, package: &[String]) -> Option<JavaPart> {
        if self.test_roots.iter().any(|test_root| test_root == root) {
            return Some(JavaPart::Test(root.to_owned()));
        }
        if !self.main_roots.iter().any(|main_root| main_root == root) {
            return None;
        }
        let below = package.strip_prefix(self.base.as_deref()?)?;
        Some(
            below
                .first()
                .map_or(JavaPart::Base, |name| JavaPart::Package(name.clone())),
        )
    }
}

/// One part of a Java project, which the draft makes one layer.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum JavaPart {
    /// The files directly in the base package, in each main root.
    Base,
    /// The package with this name directly under the base, with its packages, in each main
    /// root.
    Package(String),
    /// The test root with this path, as a prefix of the paths under it.
    Test(String),
}

/// Groups the Java files into projects, in the byte order of their folders. Each file is given
/// as the source root that it gives and the parts of its package: `api/src/main/java/` and
/// `["com", "acme"]` for `api/src/main/java/com/acme/Gift.java` with `package com.acme;`.
/// A file that gives no root is not given.
///
/// A file in a hidden folder (a folder whose name starts with `.`, below the top of the
/// repository) is left out, as the draft leaves it out everywhere. Only the files of the main
/// roots set the base of a project: a package that only a test root has does not move it.
///
/// Each file is read once, so the cost grows with the number of files.
#[must_use]
pub fn java_projects<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [String])>,
) -> Vec<JavaProject> {
    let mut projects: BTreeMap<String, Collected> = BTreeMap::new();
    for (root, package) in files {
        if is_hidden(root) {
            continue;
        }
        let collected = projects.entry(project_folder(root)).or_default();
        if is_test_root(root) {
            let _ = collected.test_roots.insert(root.to_owned());
        } else {
            let _ = collected.main_roots.insert(root.to_owned());
            collected.base = Some(match collected.base.take() {
                None => package.to_vec(),
                Some(base) => common_start(&base, package),
            });
        }
    }
    projects
        .into_iter()
        .map(|(folder, collected)| JavaProject {
            folder,
            main_roots: collected.main_roots.into_iter().collect(),
            test_roots: collected.test_roots.into_iter().collect(),
            base: collected.base,
        })
        .collect()
}

/// What [`java_projects`] has read of one project so far.
#[derive(Debug, Default)]
struct Collected {
    main_roots: BTreeSet<String>,
    test_roots: BTreeSet<String>,
    base: Option<Vec<String>>,
}

/// True when a folder of `root` has a name that starts with `.`.
fn is_hidden(root: &str) -> bool {
    root.split('/').any(|name| name.starts_with('.'))
}

/// True when `root` is a test root: its path ends in `src/test/java/`, as a whole name of
/// folders (`mysrc/test/java/` is not one).
fn is_test_root(root: &str) -> bool {
    root == TEST_ROOT_END || root.ends_with(&format!("/{TEST_ROOT_END}"))
}

/// The project folder of `root`: the folder that holds its last `src` folder, or `root` itself
/// when no folder of it is named `src`. The last one is the one nearest the code: a repository
/// that has `src/` above its project folders does not make them one project.
fn project_folder(root: &str) -> String {
    let mut end = 0;
    let mut folder = None;
    for name in root.split('/') {
        if name == "src" {
            folder = Some(end);
        }
        end += name.len() + 1;
    }
    folder.map_or_else(|| root.to_owned(), |end| root[..end].to_owned())
}

/// The longest run of leading parts that `left` and `right` share.
fn common_start(left: &[String], right: &[String]) -> Vec<String> {
    left.iter()
        .zip(right)
        .take_while(|(a, b)| a == b)
        .map(|(part, _)| part.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    //! Unit tests of the pure function (docs/design/java-draft.md, "How we'll know it works",
    //! test 1). The draft that uses it is tested through the binary.

    use super::*;

    fn package(name: &str) -> Vec<String> {
        if name.is_empty() {
            return Vec::new();
        }
        name.split('.').map(str::to_owned).collect()
    }

    fn projects_of(files: &[(&str, &str)]) -> Vec<JavaProject> {
        let packages: Vec<(&str, Vec<String>)> = files
            .iter()
            .map(|(root, name)| (*root, package(name)))
            .collect();
        java_projects(
            packages
                .iter()
                .map(|(root, parts)| (*root, parts.as_slice())),
        )
    }

    fn base_of(project: &JavaProject) -> Option<String> {
        project.base.as_ref().map(|parts| parts.join("."))
    }

    #[test]
    fn one_root_gives_one_project_with_the_common_package_as_its_base() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/main/java/", "com.acme.app.shared.util"),
            ("api/src/main/java/", "com.acme.app.web"),
        ]);
        assert_eq!(
            projects,
            vec![JavaProject {
                folder: "api/".to_owned(),
                main_roots: vec!["api/src/main/java/".to_owned()],
                test_roots: vec![],
                base: Some(package("com.acme.app")),
            }]
        );
    }

    #[test]
    fn a_test_only_package_does_not_move_the_base_of_its_project() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/main/java/", "com.acme.app.web"),
            ("api/src/test/java/", "com.acme.app.domain"),
            // A fixture package, wider than the base: it would cut the base to `com`.
            ("api/src/test/java/", "com.fixtures"),
        ]);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].folder, "api/");
        assert_eq!(projects[0].main_roots, vec!["api/src/main/java/"]);
        assert_eq!(projects[0].test_roots, vec!["api/src/test/java/"]);
        assert_eq!(base_of(&projects[0]).as_deref(), Some("com.acme.app"));
    }

    #[test]
    fn two_projects_have_each_their_own_base() {
        let projects = projects_of(&[
            ("billing/src/main/java/", "org.shop.billing.invoice"),
            ("billing/src/main/java/", "org.shop.billing.tax"),
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/main/java/", "com.acme.app.web"),
        ]);
        let seen: Vec<(&str, Option<String>)> = projects
            .iter()
            .map(|project| (project.folder.as_str(), base_of(project)))
            .collect();
        assert_eq!(
            seen,
            vec![
                ("api/", Some("com.acme.app".to_owned())),
                ("billing/", Some("org.shop.billing".to_owned())),
            ]
        );
    }

    #[test]
    fn files_that_share_no_first_part_have_the_unnamed_package_as_base() {
        let projects = projects_of(&[
            ("src/main/java/", "com.acme.orders"),
            ("src/main/java/", "org.shop.billing"),
        ]);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].folder, "");
        assert_eq!(projects[0].base, Some(Vec::new()));
    }

    #[test]
    fn a_file_directly_in_the_base_is_the_base_when_it_is_the_shortest_package() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app"),
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/main/java/", "com.acme.app.web"),
        ]);
        assert_eq!(base_of(&projects[0]).as_deref(), Some("com.acme.app"));
    }

    #[test]
    fn one_file_in_the_unnamed_package_of_a_root_gives_no_base_part() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app"),
            ("api/src/main/java/", ""),
        ]);
        assert_eq!(projects[0].base, Some(Vec::new()));
    }

    #[test]
    fn a_file_in_a_hidden_folder_is_left_out() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app.domain"),
            // An example tree of Java files: it would cut the base to `com`.
            (".claude/examples/src/main/java/", "com.other"),
            ("api/.cache/src/main/java/", "org.cached"),
        ]);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].folder, "api/");
        assert_eq!(
            base_of(&projects[0]).as_deref(),
            Some("com.acme.app.domain")
        );
    }

    #[test]
    fn a_root_with_no_src_folder_is_its_own_project() {
        let projects = projects_of(&[
            ("tools/gen/", "gen.core"),
            ("tools/gen/", "gen.util"),
            ("", "app.main"),
        ]);
        let seen: Vec<(&str, &[String], Option<String>)> = projects
            .iter()
            .map(|project| {
                (
                    project.folder.as_str(),
                    project.main_roots.as_slice(),
                    base_of(project),
                )
            })
            .collect();
        assert_eq!(
            seen,
            vec![
                ("", [String::new()].as_slice(), Some("app.main".to_owned())),
                (
                    "tools/gen/",
                    ["tools/gen/".to_owned()].as_slice(),
                    Some("gen".to_owned())
                ),
            ]
        );
    }

    #[test]
    fn several_main_roots_of_a_project_share_one_base() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/generated/java/", "com.acme.app.dto"),
            ("api/src/generated/java/", "com.acme.app.dto"),
        ]);
        assert_eq!(projects.len(), 1);
        assert_eq!(
            projects[0].main_roots,
            vec!["api/src/generated/java/", "api/src/main/java/"]
        );
        assert_eq!(base_of(&projects[0]).as_deref(), Some("com.acme.app"));
    }

    #[test]
    fn a_root_that_only_looks_like_a_test_root_is_a_main_root() {
        let projects = projects_of(&[("mysrc/test/java/", "com.acme.app")]);
        assert_eq!(projects[0].main_roots, vec!["mysrc/test/java/"]);
        assert_eq!(projects[0].test_roots, Vec::<String>::new());
    }

    #[test]
    fn the_last_src_folder_names_the_project() {
        let projects = projects_of(&[("src/api/src/main/java/", "com.acme.app")]);
        assert_eq!(projects[0].folder, "src/api/");
    }

    #[test]
    fn a_test_root_at_the_top_belongs_to_the_project_at_the_top() {
        let projects = projects_of(&[
            ("src/main/java/", "com.acme.app.domain"),
            ("src/test/java/", "com.acme.app.domain"),
        ]);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].folder, "");
        assert_eq!(projects[0].test_roots, vec!["src/test/java/"]);
    }

    #[test]
    fn a_project_with_test_roots_only_has_no_base() {
        let projects = projects_of(&[("api/src/test/java/", "com.acme.app")]);
        assert_eq!(projects[0].base, None);
        assert_eq!(projects[0].main_roots, Vec::<String>::new());
        assert_eq!(projects[0].test_roots, vec!["api/src/test/java/"]);
    }

    #[test]
    fn a_file_is_in_the_package_directly_under_the_base_at_any_depth() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app"),
            ("api/src/main/java/", "com.acme.app.domain.model"),
            ("api/src/test/java/", "com.fixtures"),
        ]);
        let project = &projects[0];
        assert_eq!(
            project.part_of("api/src/main/java/", &package("com.acme.app.domain.model")),
            Some(JavaPart::Package("domain".to_owned()))
        );
        assert_eq!(
            project.part_of("api/src/main/java/", &package("com.acme.app")),
            Some(JavaPart::Base)
        );
        assert_eq!(
            project.part_of("api/src/test/java/", &package("com.fixtures")),
            Some(JavaPart::Test("api/src/test/java/".to_owned()))
        );
    }

    #[test]
    fn a_file_of_another_root_or_outside_the_base_is_in_no_part() {
        let projects = projects_of(&[
            ("api/src/main/java/", "com.acme.app.domain"),
            ("api/src/main/java/", "com.acme.app.web"),
        ]);
        let project = &projects[0];
        assert_eq!(
            project.part_of("billing/src/main/java/", &package("com.acme.app.domain")),
            None
        );
        assert_eq!(
            project.part_of("api/src/main/java/", &package("org.other.domain")),
            None
        );
        assert_eq!(project.part_of("api/src/main/java/", &package("com")), None);
    }

    #[test]
    fn a_project_with_the_unnamed_base_has_a_part_for_each_first_package() {
        let projects = projects_of(&[
            ("src/main/java/", "orders.web"),
            ("src/main/java/", "billing"),
        ]);
        assert_eq!(
            projects[0].part_of("src/main/java/", &package("orders.web")),
            Some(JavaPart::Package("orders".to_owned()))
        );
    }

    #[test]
    fn no_files_give_no_projects() {
        assert_eq!(projects_of(&[]), Vec::<JavaProject>::new());
    }
}
