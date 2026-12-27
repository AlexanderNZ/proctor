// TEMP debug tool, never committed.
use ast_grep_language::{LanguageExt, SupportLang};
#[test]
fn dump() {
    let file = std::env::var("DUMP_FILE").unwrap();
    let source = std::fs::read_to_string(&file).unwrap();
    let lang = match file.rsplit('.').next().unwrap() {
        "java" => SupportLang::Java,
        "ts" => SupportLang::TypeScript,
        "tsx" => SupportLang::Tsx,
        "cs" => SupportLang::CSharp,
        _ => SupportLang::Rust,
    };
    let root = lang.ast_grep(&source);
    println!("{}", root.root().get_inner_node().to_sexp());
}

#[test]
fn lines() {
    use proctor::language::Language;
    use proctor::rules::{REGISTRY, RuleKind};
    let file = std::env::var("H1_FILE").unwrap();
    let source = std::fs::read_to_string(&file).unwrap();
    let lang = Language::of_path(&file).unwrap();
    let rule = REGISTRY
        .iter()
        .find(|r| r.id == "no-stack-trace-in-response")
        .unwrap();
    let RuleKind::Pattern(patterns) = rule.kind else {
        panic!()
    };
    let p = patterns
        .iter()
        .find(|p| p.language == lang)
        .unwrap()
        .compile()
        .unwrap();
    let marked: Vec<usize> = source
        .lines()
        .enumerate()
        .filter(|(_, l)| l.trim_end().ends_with("// proctor: expect"))
        .map(|(i, _)| i + 1)
        .collect();
    let found: Vec<usize> = p.find(&source).into_iter().map(|m| m.line).collect();
    let missing: Vec<_> = marked.iter().filter(|l| !found.contains(l)).collect();
    let extra: Vec<_> = found.iter().filter(|l| !marked.contains(l)).collect();
    println!(
        "MISSING {missing:?} EXTRA {extra:?} (marked {}, found {})",
        marked.len(),
        found.len()
    );
}
