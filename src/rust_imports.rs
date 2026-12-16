//! The Rust readers of the layer rules: the import reader of L1 and L2 ([`rust_imports`]) and
//! the package path reader of L3 ([`rust_package_paths`]). Both walk the tree in one way and
//! differ in which paths they keep (docs/design/layers.md, "What 'depends on' means" and
//! "L3 `no-banned-package-import`", the Rust rows).

use std::collections::BTreeSet;
use std::ops::Bound;

use ast_grep_core::Node;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_language::{LanguageExt, SupportLang};

use crate::language::Language;
use crate::pattern::first_line_width;

/// One import that [`rust_imports`] read: a path of the file and the file it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustImport {
    /// The path with each part of a `use` group written out, as `crate::b::c` for the
    /// item `b::c` of `use crate::{a, b::c}`.
    pub path: String,
    /// The line where the path is written, counted from 1.
    pub line: usize,
    /// The column where the path is written, counted from 1 in characters.
    pub column: usize,
    /// How many characters of its first line the written path covers, at least 1: the item
    /// `b::c` of a group, and not the path with the group written out.
    pub width: usize,
    /// The name of the innermost function that holds the path, or `None` when no function
    /// holds it.
    pub function: Option<String>,
    /// The file that the path names, or `None` when proctor cannot name one.
    pub target: Option<String>,
}

/// The kinds of node that the reader does not look into. A visibility marker holds a path
/// that is not an import. A token tree (the content of a macro call, of a macro definition
/// and of an attribute argument) is loose tokens: the grammar makes no path node in it, so
/// the reader reads no path there (docs/design/layers.md, "What proctor can't see"). The
/// entries `token_tree` and `macro_definition` keep that so if a grammar makes path nodes in
/// a token tree; the macro tests in this file pass with or without them today.
const SKIPPED_KINDS: &[&str] = &["visibility_modifier", "token_tree", "macro_definition"];

/// The kinds of node that are one path with `::` in it, written in code.
const SCOPED_KINDS: &[&str] = &["scoped_identifier", "scoped_type_identifier"];

type RustNode<'r> = Node<'r, StrDoc<SupportLang>>;

/// Reads every import of the Rust file `path` whose text is `source`, in source order.
///
/// An import is a path that starts with `crate::`, `super::`, `self::` or the name of a
/// module that the file declares with `mod name;`, in a `use` line or anywhere else in the
/// code (docs/design/layers.md, "What 'depends on' means"). A path that starts with any
/// other name is not read. `files` is the set of files that git would commit, each one a
/// path from the top of the repository with `/` between folders; a target is one of them.
///
/// The tree is walked once, so the cost grows with the size of `source`. A path costs work in
/// its own length, in the depth of the inline modules around it and, for its target, in the
/// depth of the folders of `files` (never in the length of the path), each lookup being a
/// search in the set.
#[must_use]
pub fn rust_imports(path: &str, source: &str, files: &BTreeSet<String>) -> Vec<RustImport> {
    let location = CrateLocation::of(path);
    let tree = Language::Rust.grammar().ast_grep(source);
    let root = tree.root();
    let mut reader = Reader {
        purpose: Purpose::Imports,
        location: location.as_ref(),
        files,
        modules: vec![Scope {
            declared: declared_modules(root.children(), Purpose::Imports),
        }],
        names: Vec::new(),
        imports: Vec::new(),
        packages: Vec::new(),
    };
    reader.walk(root);
    reader.imports
}

/// One package path that [`rust_package_paths`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustPackagePath {
    /// The path as written, with each part of a `use` group written out, and with no leading
    /// `::`: `tokio::sync::mpsc` for the item `sync::mpsc` of `use ::tokio::{sync::mpsc}`.
    pub path: String,
    /// The line where the path is written, counted from 1. For a path that starts with `::`,
    /// it is the line of the `::`.
    pub line: usize,
    /// The column where the path is written, counted from 1 in characters. For a path that
    /// starts with `::`, it is the column of the `::`.
    pub column: usize,
    /// How many characters of its first line the written path covers, at least 1.
    pub width: usize,
    /// The name of the innermost function that holds the path, or `None` when no function
    /// holds it.
    pub function: Option<String>,
}

/// Reads every package path of the Rust file whose text is `source`, in source order.
///
/// A package path is one of these: a path in a `use` line (any number of parts); a path of two
/// or more parts in the rest of the code, which includes the path of an attribute
/// (`#[tokio::main]`) and the path of a macro (`sqlx::query!(..)`); the name in
/// `extern crate x;`. A leading `::` is dropped. A path that starts with `crate`, `super` or
/// `self`, or with a module that the file declares with `mod name;` or `mod name { … }`, is
/// not read, and neither is the extern crate `self`. The arguments of an attribute and the
/// body of a macro call are not read, and a name of one part outside a `use` line is never
/// read (docs/design/layers.md, "L3 `no-banned-package-import`", the Rust row).
///
/// The tree is walked once, as for [`rust_imports`], so the cost grows with the size of
/// `source`.
#[must_use]
pub fn rust_package_paths(source: &str) -> Vec<RustPackagePath> {
    let tree = Language::Rust.grammar().ast_grep(source);
    let root = tree.root();
    let no_files = BTreeSet::new();
    let mut reader = Reader {
        purpose: Purpose::Packages,
        location: None,
        files: &no_files,
        modules: vec![Scope {
            declared: declared_modules(root.children(), Purpose::Packages),
        }],
        names: Vec::new(),
        imports: Vec::new(),
        packages: Vec::new(),
    };
    reader.walk(root);
    reader.packages
}

/// The `src/` folder of the crate that holds the Rust file `path`, as written in the list of
/// files, or `None` for a file with no targets: one with no `src/` folder above it, and one in
/// `src/bin/`, which is a crate of its own.
#[must_use]
pub fn crate_src_folder(path: &str) -> Option<String> {
    CrateLocation::of(path).map(|location| location.src)
}

/// What a walk of the tree is for. The two purposes share the walk and keep different paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// The imports of L1 and L2: the paths that lead to a file of the crate.
    Imports,
    /// The package paths of L3: the paths that name something outside the file.
    Packages,
}

/// Where a file is in its crate: the `src/` folder and the modules from the crate root down
/// to the file's own module.
#[derive(Debug)]
struct CrateLocation {
    /// The `src/` folder, as written in `files`: `src`, or `crates/x/src`.
    src: String,
    /// The module of the file: `a::b` for `src/a/b.rs` and for `src/a/b/mod.rs`, and no
    /// module for `src/lib.rs` and `src/main.rs`.
    module: Vec<String>,
}

impl CrateLocation {
    /// The place of a file, or `None` when it has no targets: a file with no `src/` folder
    /// above it, a file in `src/bin/` (a crate of its own) and a file that is not `.rs`.
    fn of(path: &str) -> Option<Self> {
        let parts: Vec<&str> = path.split('/').collect();
        let (file_name, folders) = parts.split_last()?;
        let stem = file_name.strip_suffix(".rs")?;
        let src_index = folders.iter().rposition(|folder| *folder == "src")?;
        let below_src = &folders[src_index + 1..];
        if below_src.first() == Some(&"bin") {
            return None;
        }
        let mut module: Vec<String> = below_src
            .iter()
            .map(|folder| (*folder).to_owned())
            .collect();
        let is_crate_root = below_src.is_empty() && matches!(stem, "lib" | "main");
        let is_module_first_file = !below_src.is_empty() && stem == "mod";
        if !is_crate_root && !is_module_first_file {
            module.push(stem.to_owned());
        }
        Some(Self {
            src: folders[..=src_index].join("/"),
            module,
        })
    }

    /// The file that the module path `module` (from the crate root) names: the file of the
    /// longest leading part that is a module, else the first file of the crate.
    ///
    /// The search goes down from the crate root and stops at the first leading part with no
    /// file below its folder, because no longer part can be a module file. So the cost of a
    /// path depends on the depth of the folders in `files`, not on the length of the path.
    fn target(&self, module: &[String], files: &BTreeSet<String>) -> Option<String> {
        let mut base = self.src.clone();
        let mut found = None;
        for part in module {
            base.push('/');
            base.push_str(part);
            let length = base.len();
            for ending in [".rs", "/mod.rs"] {
                base.push_str(ending);
                let is_file = files.contains(base.as_str());
                if is_file {
                    found = Some(base.clone());
                }
                base.truncate(length);
                if is_file {
                    break;
                }
            }
            base.push('/');
            let has_files_below = files
                .range::<str, _>((Bound::Included(base.as_str()), Bound::Unbounded))
                .next()
                .is_some_and(|file| file.starts_with(&base));
            if !has_files_below {
                break;
            }
            base.truncate(length);
        }
        found.or_else(|| {
            ["lib.rs", "main.rs"]
                .into_iter()
                .map(|first| format!("{}/{first}", self.src))
                .find(|candidate| files.contains(candidate))
        })
    }
}

/// A module whose body the walk is in: the file itself, or a `mod name { … }` block.
struct Scope {
    /// The names of the modules that the module declares directly: `mod name;` only for the
    /// imports, which follow a file, and `mod name { … }` also for the package paths, which
    /// skip any module of the file.
    declared: Vec<String>,
}

/// The names of the modules that `children` declare, for `purpose`.
fn declared_modules<'r>(
    children: impl Iterator<Item = RustNode<'r>>,
    purpose: Purpose,
) -> Vec<String> {
    children
        .filter(|child| {
            child.kind() == "mod_item"
                && (purpose == Purpose::Packages || child.field("body").is_none())
        })
        .filter_map(|module| module.field("name"))
        .map(|name| name.text().into_owned())
        .collect()
}

/// One step of the walk. The walk keeps its own stack of steps, so a deep tree cannot
/// overflow the stack of the thread.
enum Step<'r> {
    Visit(RustNode<'r>),
    /// The walk leaves the body of an inline module.
    Leave,
}

/// Where a path starts from, once its first name is one that the reader follows.
enum Start<'p> {
    /// The module path from the crate root, and the parts of the path after the name that
    /// gave it.
    Module(Vec<String>, &'p [String]),
    /// No target: the file has no crate, or the path leaves the crate (`super` from the root).
    Nowhere,
}

struct Reader<'a> {
    purpose: Purpose,
    location: Option<&'a CrateLocation>,
    files: &'a BTreeSet<String>,
    /// The modules that hold the node under the walk, the file's own module first.
    modules: Vec<Scope>,
    /// The names of the inline modules among `modules`, outermost first.
    names: Vec<String>,
    /// The imports read, when `purpose` is [`Purpose::Imports`].
    imports: Vec<RustImport>,
    /// The package paths read, when `purpose` is [`Purpose::Packages`].
    packages: Vec<RustPackagePath>,
}

impl<'r> Reader<'_> {
    fn walk(&mut self, root: RustNode<'r>) {
        let mut steps = vec![Step::Visit(root)];
        while let Some(step) = steps.pop() {
            let node = match step {
                Step::Leave => {
                    let _ = self.modules.pop();
                    let _ = self.names.pop();
                    continue;
                }
                Step::Visit(node) => node,
            };
            let kind = node.kind();
            let kind: &str = &kind;
            if SKIPPED_KINDS.contains(&kind) {
                continue;
            }
            if kind == "use_declaration" {
                if let Some(argument) = node.field("argument") {
                    self.read_use_tree(&argument);
                }
            } else if kind == "extern_crate_declaration" {
                // Only the package reader keeps it: an import reader has no use for it.
                if self.is_for_packages()
                    && let Some(name) = node.field("name")
                {
                    self.add_extern_crate(&name);
                }
            } else if SCOPED_KINDS.contains(&kind) {
                if let Some(parts) = path_parts(&node, self.is_for_packages()) {
                    // A path of one part is a leading `::` and a name. It is no path in code.
                    if parts.len() >= 2 {
                        self.add(&node, &parts);
                    }
                } else {
                    // A path that starts with a generic or a qualified type. The paths
                    // inside its head are read on their own. The walk goes down the chain
                    // once, to the head, and does not visit the scoped nodes on the way.
                    let head = path_head(&node);
                    if SCOPED_KINDS.contains(&&*head.kind()) {
                        visit_in_order(&mut steps, &head);
                    } else {
                        steps.push(Step::Visit(head));
                    }
                }
            } else if kind == "mod_item" {
                if let (Some(name), Some(body)) = (node.field("name"), node.field("body")) {
                    let children: Vec<RustNode<'r>> = body.children().collect();
                    self.modules.push(Scope {
                        declared: declared_modules(children.iter().cloned(), self.purpose),
                    });
                    self.names.push(name.text().into_owned());
                    steps.push(Step::Leave);
                    steps.extend(children.into_iter().rev().map(Step::Visit));
                }
            } else {
                visit_in_order(&mut steps, &node);
            }
        }
    }

    /// Reads the paths of one `use` argument: a path, an `as` clause, a wildcard, or a group
    /// that holds more of them.
    fn read_use_tree(&mut self, argument: &RustNode<'r>) {
        let packages = self.is_for_packages();
        let mut pending = vec![(argument.clone(), Vec::<String>::new())];
        while let Some((node, prefix)) = pending.pop() {
            let kind = node.kind();
            match &*kind {
                "scoped_use_list" => {
                    let mut inner = prefix;
                    if let Some(path) = node.field("path") {
                        let Some(parts) = path_parts(&path, packages) else {
                            continue;
                        };
                        inner.extend(parts);
                    }
                    if let Some(list) = node.field("list") {
                        pending.push((list, inner));
                    }
                }
                "use_list" => {
                    // The braces, the commas and the comments of the group are no path, and the
                    // arm below drops them.
                    let items: Vec<RustNode<'r>> = node.children().collect();
                    pending.extend(items.into_iter().rev().map(|item| (item, prefix.clone())));
                }
                "use_as_clause" => {
                    let path = node.field("path");
                    if let Some(parts) = path.and_then(|path| path_parts(&path, packages)) {
                        self.add_use_path(&node, prefix, parts);
                    }
                }
                "use_wildcard" => {
                    let path = node.children().find(RustNode::is_named);
                    let parts = path
                        .and_then(|path| path_parts(&path, packages))
                        .unwrap_or_default();
                    self.add_use_path(&node, prefix, parts);
                }
                _ => {
                    if let Some(parts) = path_parts(&node, packages) {
                        self.add_use_path(&node, prefix, parts);
                    }
                }
            }
        }
    }

    /// Adds the path of a `use` item: the parts of the groups around it, then its own.
    /// The item `self` of a group names the module of the group.
    fn add_use_path(&mut self, at: &RustNode<'r>, prefix: Vec<String>, parts: Vec<String>) {
        let is_self_item = !prefix.is_empty() && parts == ["self"];
        let mut all = prefix;
        if !is_self_item {
            all.extend(parts);
        }
        self.add(at, &all);
    }

    fn is_for_packages(&self) -> bool {
        self.purpose == Purpose::Packages
    }

    /// Adds the path `parts`, written at `at`, when it starts with a name that the reader
    /// keeps.
    fn add(&mut self, at: &RustNode<'r>, parts: &[String]) {
        match self.purpose {
            Purpose::Imports => self.add_import(at, parts),
            Purpose::Packages => self.add_package(at, parts),
        }
    }

    /// Adds the package path `parts`, written at `at`, unless it starts with `crate`, `self`,
    /// `super` or the name of a module that the file declares.
    fn add_package(&mut self, at: &RustNode<'r>, parts: &[String]) {
        let Some(first) = parts.first() else {
            return;
        };
        if matches!(first.as_str(), "crate" | "self" | "super")
            || self.declaring_scope(first).is_some()
        {
            return;
        }
        let position = at.start_pos();
        self.packages.push(RustPackagePath {
            path: parts.join("::"),
            line: position.line() + 1,
            column: position.column(at) + 1,
            width: first_line_width(&at.text()),
            function: Language::Rust.enclosing_function(at),
        });
    }

    /// Adds the crate that `extern crate name;` names. `extern crate self;` names no package.
    fn add_extern_crate(&mut self, name: &RustNode<'r>) {
        let parts = [name.text().into_owned()];
        self.add_package(name, &parts);
    }

    /// Adds the import `parts`, written at `at`, when it starts with a name that the reader
    /// follows.
    fn add_import(&mut self, at: &RustNode<'r>, parts: &[String]) {
        let target = match self.start_of(parts) {
            None => return,
            Some(Start::Nowhere) => None,
            Some(Start::Module(mut module, rest)) => {
                module.extend(rest.iter().cloned());
                self.location
                    .and_then(|location| location.target(&module, self.files))
            }
        };
        let position = at.start_pos();
        self.imports.push(RustImport {
            path: parts.join("::"),
            line: position.line() + 1,
            column: position.column(at) + 1,
            width: first_line_width(&at.text()),
            function: Language::Rust.enclosing_function(at),
            target,
        });
    }

    /// Where the path `parts` starts from, or `None` when its first name is not one that the
    /// reader follows.
    fn start_of<'p>(&self, parts: &'p [String]) -> Option<Start<'p>> {
        let first = parts.first()?.as_str();
        let Some(location) = self.location else {
            return matches!(first, "crate" | "self" | "super")
                .then_some(Start::Nowhere)
                .or_else(|| self.declaring_scope(first).map(|_| Start::Nowhere));
        };
        let own_module = |depth: usize| {
            let mut module = location.module.clone();
            module.extend(self.names[..depth].iter().cloned());
            module
        };
        match first {
            "crate" => Some(Start::Module(Vec::new(), &parts[1..])),
            "self" => Some(Start::Module(own_module(self.names.len()), &parts[1..])),
            "super" => {
                let supers = parts.iter().take_while(|part| *part == "super").count();
                let mut module = own_module(self.names.len());
                if module.len() < supers {
                    return Some(Start::Nowhere);
                }
                module.truncate(module.len() - supers);
                Some(Start::Module(module, &parts[supers..]))
            }
            name => {
                let depth = self.declaring_scope(name)?;
                Some(Start::Module(own_module(depth), parts))
            }
        }
    }

    /// The number of inline modules around the module that declares `name` with `mod name;`
    /// or `mod name { … }`, or `None` when no module around the path declares it. The innermost module that
    /// declares it wins.
    fn declaring_scope(&self, name: &str) -> Option<usize> {
        self.modules
            .iter()
            .rposition(|scope| scope.declared.iter().any(|declared| declared == name))
    }
}

/// Puts the children of `node` on `steps`, so that the walk pops them in source order.
fn visit_in_order<'r>(steps: &mut Vec<Step<'r>>, node: &RustNode<'r>) {
    let children: Vec<RustNode<'r>> = node.children().collect();
    steps.extend(children.into_iter().rev().map(Step::Visit));
}

/// The head of a scoped path: the node at the end of its `path` fields. A name in the chain
/// holds no path, so a walk that needs the paths inside the path goes to the head and does not
/// visit each scoped node of the chain.
fn path_head<'r>(node: &RustNode<'r>) -> RustNode<'r> {
    let mut current = node.clone();
    while SCOPED_KINDS.contains(&&*current.kind()) {
        let Some(next) = current.field("path") else {
            break;
        };
        current = next;
    }
    current
}

/// The parts of a path made of names and `::`, as `["crate", "a", "b"]`. `None` for any other
/// node, for a path that starts with a generic or qualified type, and, unless `leading_colons`
/// is true, for a path that starts with `::`. With `leading_colons` true that `::` is dropped.
fn path_parts(node: &RustNode<'_>, leading_colons: bool) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut current = node.clone();
    loop {
        let kind = current.kind();
        if SCOPED_KINDS.contains(&&*kind) {
            parts.push(current.field("name")?.text().into_owned());
            if let Some(next) = current.field("path") {
                current = next;
            } else if leading_colons {
                parts.reverse();
                return Some(parts);
            } else {
                return None;
            }
        } else if matches!(
            &*kind,
            "identifier" | "type_identifier" | "crate" | "self" | "super"
        ) {
            parts.push(current.text().into_owned());
            parts.reverse();
            return Some(parts);
        } else {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the rules that use it do not exist yet, so no output
    //! of the built binary shows what it reads.

    use std::time::{Duration, Instant};

    use super::*;

    /// What a test checks of each import: path, line, column and target.
    type Seen = (String, usize, usize, Option<String>);

    fn files(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|file| (*file).to_owned()).collect()
    }

    fn read(path: &str, source: &str, list: &[&str]) -> Vec<Seen> {
        rust_imports(path, source, &files(list))
            .into_iter()
            .map(|import| (import.path, import.line, import.column, import.target))
            .collect()
    }

    fn seen(path: &str, line: usize, column: usize, target: Option<&str>) -> Seen {
        (path.to_owned(), line, column, target.map(str::to_owned))
    }

    /// The paths and the targets only, for a test about where a path leads.
    fn leads(path: &str, source: &str, list: &[&str]) -> Vec<(String, Option<String>)> {
        read(path, source, list)
            .into_iter()
            .map(|(path, _, _, target)| (path, target))
            .collect()
    }

    fn lead(path: &str, target: Option<&str>) -> (String, Option<String>) {
        (path.to_owned(), target.map(str::to_owned))
    }

    #[test]
    fn a_use_line_with_crate_leads_to_the_file_of_the_module() {
        let found = read(
            "src/web/mod.rs",
            "use crate::domain::Order;\n",
            &["src/domain.rs", "src/web/mod.rs", "src/lib.rs"],
        );

        assert_eq!(
            found,
            [seen("crate::domain::Order", 1, 5, Some("src/domain.rs"))]
        );
    }

    #[test]
    fn a_path_that_starts_with_colons_is_no_import_even_when_the_file_declares_the_module() {
        let source = "mod a;\nfn f() { ::a::x(); }\nuse ::a::y;\n";

        assert_eq!(read("src/lib.rs", source, &["src/a.rs", "src/lib.rs"]), []);
    }

    #[test]
    fn each_path_of_a_use_group_is_one_import_at_the_line_of_that_path() {
        let source =
            "use crate::{\n    a,\n    b::c,\n    d::{\n        e,\n        f::g,\n    },\n};\n";
        let found = read(
            "src/lib.rs",
            source,
            &[
                "src/a.rs",
                "src/b.rs",
                "src/d/f.rs",
                "src/d.rs",
                "src/lib.rs",
            ],
        );

        assert_eq!(
            found,
            [
                seen("crate::a", 2, 5, Some("src/a.rs")),
                seen("crate::b::c", 3, 5, Some("src/b.rs")),
                seen("crate::d::e", 5, 9, Some("src/d.rs")),
                seen("crate::d::f::g", 6, 9, Some("src/d/f.rs")),
            ]
        );
    }

    #[test]
    fn a_group_item_self_is_the_path_of_the_group_and_an_as_clause_keeps_its_path() {
        let source = "use crate::a::{self, b as c};\nuse crate::d as e;\nuse crate::f::*;\n";
        let found = leads(
            "src/lib.rs",
            source,
            &["src/a.rs", "src/a/b.rs", "src/d.rs", "src/f.rs"],
        );

        assert_eq!(
            found,
            [
                lead("crate::a", Some("src/a.rs")),
                lead("crate::a::b", Some("src/a/b.rs")),
                lead("crate::d", Some("src/d.rs")),
                lead("crate::f", Some("src/f.rs")),
            ]
        );
    }

    #[test]
    fn a_wildcard_and_a_self_item_keep_the_module_that_they_name() {
        let list = ["src/a.rs", "src/a/b.rs", "src/lib.rs", "src/web.rs"];
        let source = "use self::*;\nuse crate::a::{b::*, self};\nuse crate::a::{*};\nmod web;\nuse web::{self, X};\nuse web as w;\nuse web::*;\n";

        assert_eq!(
            leads("src/lib.rs", source, &list),
            [
                lead("self", Some("src/lib.rs")),
                lead("crate::a::b", Some("src/a/b.rs")),
                lead("crate::a", Some("src/a.rs")),
                lead("crate::a", Some("src/a.rs")),
                lead("web", Some("src/web.rs")),
                lead("web::X", Some("src/web.rs")),
                lead("web", Some("src/web.rs")),
                lead("web", Some("src/web.rs")),
            ]
        );
    }

    #[test]
    fn a_comment_in_a_use_group_is_not_a_path() {
        let source = "use crate::{\n    a, // crate::z::X\n    /* crate::y::Y */ b,\n};\n";
        let found = leads("src/lib.rs", source, &["src/a.rs", "src/b.rs"]);

        assert_eq!(
            found,
            [
                lead("crate::a", Some("src/a.rs")),
                lead("crate::b", Some("src/b.rs"))
            ]
        );
    }

    #[test]
    fn a_group_with_no_path_in_front_holds_whole_paths() {
        let found = leads(
            "src/lib.rs",
            "use {crate::a::X, std::fmt};\n",
            &["src/a.rs", "src/lib.rs"],
        );

        assert_eq!(found, [lead("crate::a::X", Some("src/a.rs"))]);
    }

    #[test]
    fn a_path_in_code_is_read_in_a_call_a_type_a_pattern_and_an_attribute() {
        let source = "\
fn f(x: crate::a::T) -> crate::b::U {
    let y = crate::c::make();
    match x {
        crate::d::E::V => {}
        _ => {}
    }
    let z = crate::e::S { n: 1 };
    y
}
#[crate::g::marker]
struct W;
";
        let found = read(
            "src/lib.rs",
            source,
            &[
                "src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs", "src/e.rs", "src/g.rs",
            ],
        );

        assert_eq!(
            found,
            [
                seen("crate::a::T", 1, 9, Some("src/a.rs")),
                seen("crate::b::U", 1, 25, Some("src/b.rs")),
                seen("crate::c::make", 2, 13, Some("src/c.rs")),
                seen("crate::d::E::V", 4, 9, Some("src/d.rs")),
                seen("crate::e::S", 7, 13, Some("src/e.rs")),
                seen("crate::g::marker", 10, 3, Some("src/g.rs")),
            ]
        );
    }

    #[test]
    fn a_path_with_generic_arguments_is_read_once_for_each_path_in_it() {
        let found = leads(
            "src/lib.rs",
            "fn f() { let v = crate::a::Wrap::<crate::b::T>::new(); }\n",
            &["src/a.rs", "src/b.rs"],
        );

        assert_eq!(
            found,
            [
                lead("crate::a::Wrap", Some("src/a.rs")),
                lead("crate::b::T", Some("src/b.rs")),
            ]
        );
    }

    #[test]
    fn a_path_in_a_visibility_marker_is_not_an_import() {
        let source = "pub(in crate::a) fn f() {}\npub(crate) fn g() {}\npub(super) fn h() {}\npub(in crate::a) use crate::b::X;\n";
        let found = leads("src/lib.rs", source, &["src/a.rs", "src/b.rs"]);

        assert_eq!(found, [lead("crate::b::X", Some("src/b.rs"))]);
    }

    #[test]
    fn a_path_inside_a_macro_call_an_attribute_argument_or_a_macro_rule_is_not_read() {
        let source = "\
fn f() {
    println!(\"{}\", crate::a::X);
    vec![crate::a::Y];
}
#[derive(crate::a::Z)]
struct S;
macro_rules! m { () => { crate::a::W } }
";

        assert_eq!(leads("src/lib.rs", source, &["src/a.rs"]), []);
    }

    #[test]
    fn the_path_of_a_macro_itself_is_read() {
        let found = leads(
            "src/lib.rs",
            "fn f() { crate::a::shout!(crate::b::X); }\n",
            &["src/a.rs", "src/b.rs"],
        );

        assert_eq!(found, [lead("crate::a::shout", Some("src/a.rs"))]);
    }

    #[test]
    fn a_name_in_a_comment_or_a_string_is_not_read() {
        let source = "// use crate::a::X;\n/// crate::a::Y\nconst S: &str = \"crate::a::Z\";\n";

        assert_eq!(leads("src/lib.rs", source, &["src/a.rs"]), []);
    }

    #[test]
    fn the_name_of_a_module_that_the_file_declares_with_mod_starts_a_path() {
        let source = "mod web;\nmod store;\nuse web::Session;\nfn f() { store::open(); }\n";
        let found = leads(
            "src/lib.rs",
            source,
            &["src/web.rs", "src/store/mod.rs", "src/lib.rs"],
        );

        assert_eq!(
            found,
            [
                lead("web::Session", Some("src/web.rs")),
                lead("store::open", Some("src/store/mod.rs")),
            ]
        );
    }

    #[test]
    fn a_mod_declaration_after_the_path_still_counts() {
        let found = leads(
            "src/lib.rs",
            "use web::Session;\nmod web;\n",
            &["src/web.rs"],
        );

        assert_eq!(found, [lead("web::Session", Some("src/web.rs"))]);
    }

    #[test]
    fn a_declared_module_of_a_nested_file_is_below_the_module_of_the_file() {
        let found = leads(
            "src/a/b.rs",
            "mod c;\nuse c::X;\n",
            &["src/a/b.rs", "src/a/b/c.rs"],
        );

        assert_eq!(found, [lead("c::X", Some("src/a/b/c.rs"))]);
    }

    #[test]
    fn a_mod_with_a_body_does_not_start_a_path_and_a_name_from_an_earlier_use_has_no_import() {
        let source = "mod inline { pub fn f() {} }\nuse std::fmt;\nuse crate::a;\nfn g() { inline::f(); fmt::format(x); a::run(); }\n";
        let found = leads("src/lib.rs", source, &["src/a.rs"]);

        assert_eq!(found, [lead("crate::a", Some("src/a.rs"))]);
    }

    #[test]
    fn a_name_that_a_nested_module_declares_does_not_start_a_path_outside_it() {
        let source = "mod outer { mod inner; fn f() { inner::x(); } }\nfn g() { inner::y(); }\n";
        let found = read("src/lib.rs", source, &["src/outer/inner.rs"]);

        assert_eq!(found, [seen("inner::x", 1, 33, Some("src/outer/inner.rs"))]);
    }

    #[test]
    fn a_path_that_starts_with_a_capital_self_or_a_crate_name_is_not_read() {
        let source = "impl A { fn f() -> Self { Self::new() } }\nuse std::io;\nuse ::crate_x::y;\nfn g() { other::f(); }\n";

        assert_eq!(leads("src/lib.rs", source, &["src/a.rs"]), []);
    }

    #[test]
    fn crate_is_the_nearest_src_folder_above_the_file() {
        let list = [
            "crates/x/src/lib.rs",
            "crates/x/src/a.rs",
            "crates/x/src/m/src/a.rs",
            "crates/x/src/m/src/lib.rs",
            "src/a.rs",
        ];

        assert_eq!(
            leads("crates/x/src/lib.rs", "use crate::a;\n", &list),
            [lead("crate::a", Some("crates/x/src/a.rs"))]
        );
        assert_eq!(
            leads("crates/x/src/m/src/b.rs", "use crate::a;\n", &list),
            [lead("crate::a", Some("crates/x/src/m/src/a.rs"))]
        );
    }

    #[test]
    fn a_file_with_no_src_above_it_has_imports_and_no_targets() {
        let list = ["src/a.rs", "a.rs", "tests/a.rs", "lib/a.rs"];

        for path in ["a.rs", "lib/b.rs", "srcs/b.rs"] {
            assert_eq!(
                leads(path, "use crate::a;\n", &list),
                [lead("crate::a", None)],
                "{path}"
            );
        }
    }

    #[test]
    fn a_file_in_src_bin_or_outside_src_has_no_targets() {
        let list = ["src/a.rs", "src/lib.rs", "src/bin/tool.rs"];
        let source = "use crate::a;\nuse self::b;\nuse super::c;\nmod d;\nuse d::E;\n";
        let expect = [
            lead("crate::a", None),
            lead("self::b", None),
            lead("super::c", None),
            lead("d::E", None),
        ];

        for path in [
            "src/bin/tool.rs",
            "src/bin/tool/main.rs",
            "tests/it.rs",
            "examples/e.rs",
            "benches/b.rs",
            "build.rs",
        ] {
            assert_eq!(leads(path, source, &list), expect, "{path}");
        }
    }

    #[test]
    fn a_file_named_bin_below_src_is_a_module_and_not_a_binary() {
        let found = leads(
            "src/bin.rs",
            "use crate::a;\n",
            &["src/a.rs", "src/bin.rs", "src/lib.rs"],
        );

        assert_eq!(found, [lead("crate::a", Some("src/a.rs"))]);
    }

    #[test]
    fn self_and_super_follow_the_module_of_the_file() {
        let list = [
            "src/a/b.rs",
            "src/a/b/c.rs",
            "src/a/mod.rs",
            "src/a/d.rs",
            "src/e.rs",
            "src/lib.rs",
        ];
        let source = "use self::c::X;\nuse super::d::Y;\nuse super::super::e::Z;\n";

        assert_eq!(
            leads("src/a/b.rs", source, &list),
            [
                lead("self::c::X", Some("src/a/b/c.rs")),
                lead("super::d::Y", Some("src/a/d.rs")),
                lead("super::super::e::Z", Some("src/e.rs")),
            ]
        );
        assert_eq!(
            leads("src/a/mod.rs", "use self::d::Y;\nuse super::e::Z;\n", &list),
            [
                lead("self::d::Y", Some("src/a/d.rs")),
                lead("super::e::Z", Some("src/e.rs")),
            ]
        );
    }

    #[test]
    fn super_from_the_crate_root_leads_nowhere() {
        let found = leads("src/lib.rs", "use super::a;\n", &["src/a.rs", "src/lib.rs"]);

        assert_eq!(found, [lead("super::a", None)]);
    }

    #[test]
    fn super_inside_mod_tests_is_the_file_itself() {
        let source = "fn f() {}\n#[cfg(test)]\nmod tests {\n    use super::*;\n    use super::super::other::X;\n    use self::helper::H;\n    use crate::lib_item;\n}\n";
        let found = leads(
            "src/a/b.rs",
            source,
            &["src/a/b.rs", "src/a/other.rs", "src/lib.rs"],
        );

        assert_eq!(
            found,
            [
                lead("super", Some("src/a/b.rs")),
                lead("super::super::other::X", Some("src/a/other.rs")),
                lead("self::helper::H", Some("src/a/b.rs")),
                lead("crate::lib_item", Some("src/lib.rs")),
            ]
        );
    }

    #[test]
    fn super_leaves_each_inline_module_in_turn() {
        let source = "mod x {\n    mod y {\n        use super::A;\n        use super::super::B;\n        use super::super::super::C;\n    }\n    use super::D;\n}\n";
        let list = ["src/a.rs", "src/lib.rs"];
        let found = leads("src/a.rs", source, &list);

        assert_eq!(
            found,
            [
                lead("super::A", Some("src/a.rs")),
                lead("super::super::B", Some("src/a.rs")),
                lead("super::super::super::C", Some("src/lib.rs")),
                lead("super::D", Some("src/a.rs")),
            ]
        );
    }

    #[test]
    fn the_target_is_the_longest_leading_part_that_is_a_module_file() {
        let list = [
            "src/lib.rs",
            "src/a.rs",
            "src/a/b.rs",
            "src/c/mod.rs",
            "src/c/d/mod.rs",
            "src/e.rs",
            "src/e/mod.rs",
        ];
        let source = "use crate::a::b::Item;\nuse crate::a::Other;\nuse crate::c::d::f::Deep;\nuse crate::c::Thing;\nuse crate::e::Both;\nuse crate::Error;\n";

        assert_eq!(
            leads("src/lib.rs", source, &list),
            [
                lead("crate::a::b::Item", Some("src/a/b.rs")),
                lead("crate::a::Other", Some("src/a.rs")),
                lead("crate::c::d::f::Deep", Some("src/c/d/mod.rs")),
                lead("crate::c::Thing", Some("src/c/mod.rs")),
                lead("crate::e::Both", Some("src/e.rs")),
                lead("crate::Error", Some("src/lib.rs")),
            ]
        );
    }

    #[test]
    fn a_module_file_below_a_folder_with_no_module_file_is_still_a_target() {
        let found = leads(
            "src/lib.rs",
            "use crate::a::b::c::X;\nuse crate::a::z::Y;\n",
            &["src/a/b/c.rs", "src/a/q.rs", "src/lib.rs"],
        );

        assert_eq!(
            found,
            [
                lead("crate::a::b::c::X", Some("src/a/b/c.rs")),
                lead("crate::a::z::Y", Some("src/lib.rs")),
            ]
        );
    }

    #[test]
    fn a_module_first_file_beside_its_folder_is_a_target() {
        let found = leads(
            "src/lib.rs",
            "use crate::web::Session;\n",
            &["src/web.rs", "src/web/routes.rs", "src/lib.rs"],
        );

        assert_eq!(found, [lead("crate::web::Session", Some("src/web.rs"))]);
    }

    #[test]
    fn an_unknown_module_leads_to_the_crate_first_file() {
        let source = "use crate::missing::X;\n";

        assert_eq!(
            leads("src/a.rs", source, &["src/lib.rs", "src/main.rs"]),
            [lead("crate::missing::X", Some("src/lib.rs"))]
        );
        assert_eq!(
            leads("src/a.rs", source, &["src/main.rs"]),
            [lead("crate::missing::X", Some("src/main.rs"))]
        );
        assert_eq!(
            leads("src/a.rs", source, &["src/a.rs"]),
            [lead("crate::missing::X", None)]
        );
    }

    #[test]
    fn the_crate_first_file_is_not_a_leading_module_of_a_file_deeper_in_src() {
        let found = leads(
            "src/a/lib.rs",
            "use crate::b;\n",
            &["src/lib.rs", "src/a/lib.rs", "src/b.rs"],
        );

        assert_eq!(found, [lead("crate::b", Some("src/b.rs"))]);
        let found = leads(
            "src/a/main.rs",
            "use self::x::Y;\n",
            &["src/lib.rs", "src/a/main.rs"],
        );
        assert_eq!(found, [lead("self::x::Y", Some("src/a/main.rs"))]);
    }

    #[test]
    fn a_target_is_a_file_of_the_list_only() {
        let found = leads(
            "src/lib.rs",
            "use crate::a::X;\n",
            &["src/lib.rs", "src/a.txt", "other/src/a.rs"],
        );

        assert_eq!(found, [lead("crate::a::X", Some("src/lib.rs"))]);
    }

    #[test]
    fn a_path_after_wide_characters_has_its_column_in_characters() {
        let found = read(
            "src/lib.rs",
            "fn f() { let é = \"ü\"; crate::a::g(); }\n",
            &["src/a.rs"],
        );

        assert_eq!(found, [seen("crate::a::g", 1, 23, Some("src/a.rs"))]);
    }

    #[test]
    fn a_very_deep_file_is_read_without_overflowing_the_stack() {
        let depth = 5_000;
        let source = format!(
            "fn f() {{ let x = {}crate::a::g(){}; }}\n",
            "(".repeat(depth),
            ")".repeat(depth)
        );
        let found = leads("src/lib.rs", &source, &["src/a.rs"]);

        assert_eq!(found, [lead("crate::a::g", Some("src/a.rs"))]);
    }

    /// The time that the reader takes for the file that `build(parts)` makes, as the least of
    /// seven runs, so a busy machine moves the number up and not the ratio.
    fn least_time(build: &dyn Fn(usize) -> String, parts: usize, list: &[&str]) -> Duration {
        let source = build(parts);
        let known = files(list);
        (0..7)
            .map(|_| {
                let start = Instant::now();
                let found = rust_imports("src/lib.rs", &source, &known);
                let time = start.elapsed();
                assert_eq!(found.len(), 1);
                time
            })
            .min()
            .unwrap()
    }

    /// A file four times as long may take less than ten times as long: a cost that grows
    /// with the size is four times, and a cost that grows with the square of the size is
    /// sixteen times. The files are large, so a short pause of a busy machine is a small
    /// part of each time. A pause can still fall in one of the two measures, as in a build
    /// that runs many tests at once, so the measure is made again up to three times, and one
    /// round under the limit is enough: a cost with the square of the size is over the limit
    /// in every round.
    fn assert_cost_grows_with_size(build: &dyn Fn(usize) -> String, list: &[&str]) {
        let mut rounds = Vec::new();
        for _ in 0..3 {
            let small = least_time(build, 8_000, list);
            let large = least_time(build, 32_000, list);
            if large < small * 10 {
                return;
            }
            rounds.push((small, large));
        }
        panic!("8000 parts and 32000 parts took (in three rounds) {rounds:?}");
    }

    #[test]
    fn a_path_with_a_qualified_head_and_a_long_chain_costs_in_step_with_its_size() {
        assert_cost_grows_with_size(
            &|parts| format!("fn f() {{ <crate::a::T>::{}x(); }}\n", "a::".repeat(parts)),
            &["src/a.rs", "src/lib.rs"],
        );
    }

    #[test]
    fn a_path_with_a_generic_head_and_a_long_chain_costs_in_step_with_its_size() {
        assert_cost_grows_with_size(
            &|parts| {
                format!(
                    "fn f() {{ Wrap::<crate::a::T>::{}x(); }}\n",
                    "a::".repeat(parts)
                )
            },
            &["src/a.rs", "src/lib.rs"],
        );
    }

    #[test]
    fn a_long_path_of_crate_costs_in_step_with_its_size() {
        assert_cost_grows_with_size(
            &|parts| format!("use crate::{}x;\n", "a::".repeat(parts)),
            &["src/a.rs", "src/lib.rs"],
        );
    }

    #[test]
    fn the_paths_in_the_head_of_a_long_chain_are_each_read_once() {
        let found = leads(
            "src/lib.rs",
            "fn f() { Wrap::<crate::a::T>::b::c::d(); <crate::b::U as crate::c::Tr>::e::f(); }\n",
            &["src/a.rs", "src/b.rs", "src/c.rs"],
        );

        assert_eq!(
            found,
            [
                lead("crate::a::T", Some("src/a.rs")),
                lead("crate::b::U", Some("src/b.rs")),
                lead("crate::c::Tr", Some("src/c.rs")),
            ]
        );
    }

    /// What a test checks of each package path: path, line and column.
    type Package = (String, usize, usize);

    fn packages(source: &str) -> Vec<Package> {
        rust_package_paths(source)
            .into_iter()
            .map(|found| (found.path, found.line, found.column))
            .collect()
    }

    fn package(path: &str, line: usize, column: usize) -> Package {
        (path.to_owned(), line, column)
    }

    /// The paths only, for a test about which paths the reader takes.
    fn package_names(source: &str) -> Vec<String> {
        packages(source)
            .into_iter()
            .map(|(path, _, _)| path)
            .collect()
    }

    #[test]
    fn a_package_path_has_the_width_of_its_written_path_and_the_function_around_it() {
        let source = "use tokio::{io, sync::mpsc};\nfn run() {\n    sqlx::query(\"x\");\n}\n";

        let found: Vec<(String, usize, Option<String>)> = rust_package_paths(source)
            .into_iter()
            .map(|found| (found.path, found.width, found.function))
            .collect();

        assert_eq!(
            found,
            [
                ("tokio::io".to_owned(), 2, None),
                ("tokio::sync::mpsc".to_owned(), 10, None),
                ("sqlx::query".to_owned(), 11, Some("run".to_owned())),
            ]
        );
    }

    #[test]
    fn every_path_of_a_use_line_is_read_with_the_parts_of_its_groups() {
        let source = "use sqlx::Pool;\nuse tokio::{io, sync::mpsc};\nuse serde as s;\nuse rand::*;\nuse reqwest::{self};\nuse anyhow;\npub use clap::Parser;\n";

        assert_eq!(
            packages(source),
            [
                package("sqlx::Pool", 1, 5),
                package("tokio::io", 2, 13),
                package("tokio::sync::mpsc", 2, 17),
                package("serde", 3, 5),
                package("rand", 4, 5),
                package("reqwest", 5, 15),
                package("anyhow", 6, 5),
                package("clap::Parser", 7, 9),
            ]
        );
    }

    #[test]
    fn a_path_of_two_parts_in_code_is_read_in_a_call_a_type_a_pattern_and_an_attribute() {
        let source = "\
fn f(x: sqlx::Pool) -> tokio::Handle {
    let y = serde::make();
    match x {
        rand::E::V => {}
        _ => {}
    }
    let z = clap::S { n: 1 };
    y
}
#[tokio::main]
struct W;
";

        assert_eq!(
            packages(source),
            [
                package("sqlx::Pool", 1, 9),
                package("tokio::Handle", 1, 24),
                package("serde::make", 2, 13),
                package("rand::E::V", 4, 9),
                package("clap::S", 7, 13),
                package("tokio::main", 10, 3),
            ]
        );
    }

    #[test]
    fn the_path_of_a_macro_is_read_and_the_body_of_the_call_is_not() {
        let source = "\
fn f() {
    sqlx::query!(\"select 1\", other::X);
    println!(\"{}\", rand::Y);
    vec![rand::Z];
}
macro_rules! m { () => { rand::W } }
";

        assert_eq!(packages(source), [package("sqlx::query", 2, 5)]);
    }

    #[test]
    fn the_arguments_of_an_attribute_are_not_read() {
        let source = "#[derive(sqlx::FromRow, Debug)]\nstruct S;\n#[serde(with = \"x::y\")]\nstruct T;\n#[cfg_attr(test, tokio::test)]\nfn f() {}\n";

        assert_eq!(packages(source), []);
    }

    #[test]
    fn a_name_of_one_part_outside_a_use_line_is_never_read() {
        let source =
            "fn f(sqlx: u8) { let tokio = 1; sqlx; tokio(); rand!(); }\nstruct S { serde: u8 }\n";

        assert_eq!(packages(source), []);
    }

    #[test]
    fn the_name_in_extern_crate_is_read_and_self_is_not() {
        let source =
            "extern crate sqlx;\nextern crate tokio_util as tu;\nextern crate self as me;\n";

        assert_eq!(
            packages(source),
            [package("sqlx", 1, 14), package("tokio_util", 2, 14)]
        );
    }

    #[test]
    fn a_leading_double_colon_is_dropped() {
        let source = "use ::sqlx::Foo;\nuse ::{a, b::c};\nuse ::tokio;\nfn f() { ::rand::run(); let t: ::clap::T; }\n";

        assert_eq!(
            package_names(source),
            ["sqlx::Foo", "a", "b::c", "tokio", "rand::run", "clap::T"]
        );
    }

    #[test]
    fn a_leading_double_colon_with_one_name_in_code_is_not_a_path_of_two_parts() {
        assert_eq!(packages("fn f() { let t: ::sqlx; }\n"), []);
    }

    #[test]
    fn a_path_that_starts_with_crate_super_or_self_is_not_read() {
        let source = "use crate::a::X;\nuse super::b;\nuse self::c;\nuse crate::{d, e::f};\nuse super::*;\nfn f() { crate::a::g(); super::h(); self::i(); }\n";

        assert_eq!(packages(source), []);
    }

    #[test]
    fn a_path_that_starts_with_a_module_the_file_declares_is_not_read() {
        let source = "mod web;\nmod http { pub fn get() {} }\nuse web::Session;\nuse http::get;\nfn f() { web::open(); http::get(); other::run(); }\n";

        assert_eq!(packages(source), [package("other::run", 5, 36)]);
    }

    #[test]
    fn a_mod_declaration_after_the_path_still_counts_for_packages() {
        assert_eq!(
            packages("use web::Session;\nmod web;\nuse http::get;\nmod http {}\n"),
            []
        );
    }

    #[test]
    fn a_module_that_a_nested_module_declares_does_not_hide_a_path_outside_it() {
        let source = "mod outer { mod inner; mod deep { fn f() { inner::x(); } } fn g() { inner::y(); } }\nfn h() { inner::z(); }\n";

        assert_eq!(package_names(source), ["inner::z"]);
    }

    #[test]
    fn a_name_that_a_mod_with_a_body_declares_in_one_module_hides_a_path_in_it_only() {
        let source = "mod outer { mod http {} fn f() { http::get(); } }\nfn g() { http::put(); }\n";

        assert_eq!(package_names(source), ["http::put"]);
    }

    #[test]
    fn a_path_with_generic_arguments_is_read_once_for_each_path_in_it_for_packages() {
        let source =
            "fn f() { let v = sqlx::Wrap::<tokio::T>::new(); <rand::U as clap::Tr>::e(); }\n";

        assert_eq!(
            package_names(source),
            ["sqlx::Wrap", "tokio::T", "rand::U", "clap::Tr"]
        );
    }

    #[test]
    fn a_path_in_a_comment_or_a_string_is_not_a_package_path() {
        let source = "// use sqlx::X;\n/// tokio::Y\nconst S: &str = \"rand::Z\";\n";

        assert_eq!(packages(source), []);
    }

    #[test]
    fn a_package_path_after_wide_characters_has_its_column_in_characters() {
        assert_eq!(
            packages("fn f() { let é = \"ü\"; sqlx::query(); }\n"),
            [package("sqlx::query", 1, 23)]
        );
    }

    #[test]
    fn a_package_path_in_a_very_deep_file_is_read_without_overflowing_the_stack() {
        let depth = 5_000;
        let source = format!(
            "fn f() {{ let x = {}sqlx::g(){}; }}\n",
            "(".repeat(depth),
            ")".repeat(depth)
        );

        assert_eq!(package_names(&source), ["sqlx::g"]);
    }

    #[test]
    fn a_path_inside_a_module_with_a_body_is_read_for_packages() {
        let source = "mod outer { use sqlx::Pool; mod inner { fn f() { tokio::run(); } } }\n";

        assert_eq!(package_names(source), ["sqlx::Pool", "tokio::run"]);
    }
}
