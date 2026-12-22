use anyhow::{Result, anyhow};
use tree_sitter::{InputEdit, Language, Node, Parser, Point, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Rust,
    Javascript,
    Typescript,
    Tsx,
    Python,
    C,
    Cpp,
    Go,
    Html,
    Css,
    Json,
    Toml,
    Yaml,
    Bash,
    Plain,
}

impl Lang {
    pub fn from_path(path: &str) -> Self {
        let lower = path.to_lowercase();
        let ext = lower.rsplit('.').next().unwrap_or("");
        match ext {
            "rs" => Lang::Rust,
            "js" | "mjs" | "cjs" | "jsx" => Lang::Javascript,
            "ts" | "mts" | "cts" => Lang::Typescript,
            "tsx" => Lang::Tsx,
            "py" => Lang::Python,
            "c" | "h" => Lang::C,
            "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Lang::Cpp,
            "go" => Lang::Go,
            "html" | "htm" => Lang::Html,
            "css" => Lang::Css,
            "json" => Lang::Json,
            "toml" => Lang::Toml,
            "yaml" | "yml" => Lang::Yaml,
            "sh" | "bash" => Lang::Bash,
            _ => Lang::Plain,
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name {
            "rust" => Lang::Rust,
            "javascript" => Lang::Javascript,
            "typescript" => Lang::Typescript,
            "tsx" => Lang::Tsx,
            "python" => Lang::Python,
            "c" => Lang::C,
            "cpp" => Lang::Cpp,
            "go" => Lang::Go,
            "html" => Lang::Html,
            "css" => Lang::Css,
            "json" => Lang::Json,
            "toml" => Lang::Toml,
            "yaml" => Lang::Yaml,
            "bash" => Lang::Bash,
            _ => Lang::Plain,
        }
    }

    pub fn language(&self) -> Option<Language> {
        Some(match self {
            Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
            Lang::Javascript => tree_sitter_javascript::LANGUAGE.into(),
            Lang::Typescript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Lang::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Lang::Python => tree_sitter_python::LANGUAGE.into(),
            Lang::C => tree_sitter_c::LANGUAGE.into(),
            Lang::Cpp => tree_sitter_cpp::LANGUAGE.into(),
            Lang::Go => tree_sitter_go::LANGUAGE.into(),
            Lang::Html => tree_sitter_html::LANGUAGE.into(),
            Lang::Css => tree_sitter_css::LANGUAGE.into(),
            Lang::Json => tree_sitter_json::LANGUAGE.into(),
            Lang::Toml => tree_sitter_toml_ng::LANGUAGE.into(),
            Lang::Yaml => tree_sitter_yaml::LANGUAGE.into(),
            Lang::Bash => tree_sitter_bash::LANGUAGE.into(),
            Lang::Plain => return None,
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            Lang::Rust => "rust",
            Lang::Javascript => "javascript",
            Lang::Typescript => "typescript",
            Lang::Tsx => "tsx",
            Lang::Python => "python",
            Lang::C => "c",
            Lang::Cpp => "cpp",
            Lang::Go => "go",
            Lang::Html => "html",
            Lang::Css => "css",
            Lang::Json => "json",
            Lang::Toml => "toml",
            Lang::Yaml => "yaml",
            Lang::Bash => "bash",
            Lang::Plain => "plain",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightKind {
    Comment,
    String,
    Number,
    Keyword,
    Function,
    Type,
    Constant,
    Property,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: HighlightKind,
}

pub struct SyntaxHighlighter {
    parser: Parser,
    lang: Lang,
    tree: Option<Tree>,
}

impl SyntaxHighlighter {
    pub fn new(lang: Lang) -> Result<Self> {
        let mut parser = Parser::new();
        if let Some(language) = lang.language() {
            parser
                .set_language(&language)
                .map_err(|e| anyhow!("set language: {e}"))?;
        }
        Ok(Self {
            parser,
            lang,
            tree: None,
        })
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn parse(&mut self, source: &str) {
        if self.lang == Lang::Plain {
            self.tree = None;
            return;
        }
        self.tree = self.parser.parse(source, None);
    }

    /// Reparse after an edit, reusing the previous tree-sitter tree.
    pub fn parse_changed(&mut self, old_source: &str, new_source: &str) {
        if self.lang == Lang::Plain {
            self.tree = None;
            return;
        }
        if let Some(tree) = self.tree.as_mut()
            && let Some(edit) = compute_input_edit(old_source, new_source)
        {
            tree.edit(&edit);
        }
        self.tree = self.parser.parse(new_source, self.tree.as_ref());
    }

    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    pub fn highlight_spans(&self, source: &str) -> Vec<HighlightSpan> {
        let mut spans = Vec::new();
        let Some(tree) = &self.tree else {
            return spans;
        };
        let root = tree.root_node();
        collect_highlights(root, source, &mut spans);
        spans.sort_by_key(|s| (s.start_byte, s.end_byte));
        spans
    }
}

fn collect_highlights(node: Node, source: &str, out: &mut Vec<HighlightSpan>) {
    let kind = node.kind();
    let highlight = classify_kind(kind, node, source);
    if let Some(h) = highlight {
        let start = node.start_byte();
        let end = node.end_byte();
        if end > start {
            out.push(HighlightSpan {
                start_byte: start,
                end_byte: end,
                kind: h,
            });
        }
        // For comments/strings/numbers we usually don't recurse.
        if matches!(
            h,
            HighlightKind::Comment | HighlightKind::String | HighlightKind::Number
        ) {
            return;
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_highlights(child, source, out);
    }
}

fn classify_kind(kind: &str, node: Node, source: &str) -> Option<HighlightKind> {
    match kind {
        "line_comment" | "block_comment" | "comment" => Some(HighlightKind::Comment),
        "string_literal"
        | "string"
        | "raw_string_literal"
        | "char_literal"
        | "string_content"
        | "interpreted_string_literal"
        | "template_string"
        | "string_fragment"
        | "quoted_attribute_value"
        | "string_value"
        | "basic_string"
        | "literal_string"
        | "double_quote_scalar"
        | "single_quote_scalar"
        | "string_scalar"
        | "raw_string" => Some(HighlightKind::String),
        "integer_literal" | "float_literal" | "number" | "int_literal" | "float" | "integer"
        | "integer_scalar" | "float_scalar" | "integer_value" | "float_value" => {
            Some(HighlightKind::Number)
        }
        "true" | "false" | "boolean" | "boolean_scalar" | "null_scalar" | "self" | "super"
        | "null" | "nil" | "undefined" => Some(HighlightKind::Constant),
        "tag_name" | "at_keyword" => Some(HighlightKind::Keyword),
        "command_name" | "function_name" => Some(HighlightKind::Function),
        "attribute_name" | "property_name" | "bare_key" | "block_mapping_key" => {
            Some(HighlightKind::Property)
        }
        "class_name" | "id_name" => Some(HighlightKind::Type),
        "color_value" => Some(HighlightKind::Constant),
        "type_identifier" | "primitive_type" | "builtin_type" => Some(HighlightKind::Type),
        "field_identifier" | "property_identifier" | "shorthand_property_identifier" => {
            Some(HighlightKind::Property)
        }
        "identifier" => classify_identifier(node, source),
        _ => None,
    }
}

fn classify_identifier(node: Node, source: &str) -> Option<HighlightKind> {
    let parent = node.parent()?;
    let pk = parent.kind();
    match pk {
        "function_item"
        | "function_declaration"
        | "function_definition"
        | "method_definition"
        | "method_declaration"
        | "func_literal" => {
            // only the name field
            if is_named_field(parent, node, "name") {
                return Some(HighlightKind::Function);
            }
        }
        "call_expression" | "call" | "function_call" => {
            if is_named_field(parent, node, "function") || is_first_child(parent, node) {
                return Some(HighlightKind::Function);
            }
        }
        "type_identifier"
        | "struct_item"
        | "enum_item"
        | "trait_item"
        | "interface_declaration"
        | "class_declaration"
        | "type_alias_declaration"
        | "type_spec"
            if (is_named_field(parent, node, "name") || is_named_field(parent, node, "type")) =>
        {
            return Some(HighlightKind::Type);
        }
        _ => {}
    }
    // Heuristic: ALL_CAPS identifiers are constants
    let text = node.utf8_text(source.as_bytes()).ok()?;
    if !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_uppercase() || c.is_ascii_digit() || c == '_')
        && text.chars().any(|c| c.is_alphabetic())
    {
        return Some(HighlightKind::Constant);
    }
    let _ = text;
    None
}

fn is_named_field(parent: Node, child: Node, field: &str) -> bool {
    parent
        .child_by_field_name(field)
        .map(|n| n.id() == child.id())
        .unwrap_or(false)
}

fn is_first_child(parent: Node, child: Node) -> bool {
    parent
        .child(0)
        .map(|n| n.id() == child.id())
        .unwrap_or(false)
}

fn point_at(text: &str, byte: usize) -> Point {
    let prefix = &text[..byte];
    let row = prefix.bytes().filter(|&b| b == b'\n').count();
    let column = prefix.rfind('\n').map_or(byte, |idx| byte - idx - 1);
    Point::new(row, column)
}

fn compute_input_edit(old_source: &str, new_source: &str) -> Option<InputEdit> {
    if old_source == new_source {
        return None;
    }
    let old_bytes = old_source.as_bytes();
    let new_bytes = new_source.as_bytes();
    let min_len = old_bytes.len().min(new_bytes.len());
    let mut prefix = 0usize;
    while prefix < min_len && old_bytes[prefix] == new_bytes[prefix] {
        prefix += 1;
    }
    while prefix > 0
        && (!old_source.is_char_boundary(prefix) || !new_source.is_char_boundary(prefix))
    {
        prefix -= 1;
    }
    let old_remaining = old_bytes.len() - prefix;
    let new_remaining = new_bytes.len() - prefix;
    let max_suffix = old_remaining.min(new_remaining);
    let mut suffix = 0usize;
    while suffix < max_suffix
        && old_bytes[old_bytes.len() - 1 - suffix] == new_bytes[new_bytes.len() - 1 - suffix]
    {
        suffix += 1;
    }
    while suffix > 0
        && (!old_source.is_char_boundary(old_bytes.len() - suffix)
            || !new_source.is_char_boundary(new_bytes.len() - suffix))
    {
        suffix -= 1;
    }
    let old_end_byte = old_bytes.len() - suffix;
    let new_end_byte = new_bytes.len() - suffix;
    Some(InputEdit {
        start_byte: prefix,
        old_end_byte,
        new_end_byte,
        start_position: point_at(old_source, prefix),
        old_end_position: point_at(old_source, old_end_byte),
        new_end_position: point_at(new_source, new_end_byte),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_rust() {
        assert_eq!(Lang::from_path("main.rs"), Lang::Rust);
        assert_eq!(Lang::from_path("app.tsx"), Lang::Tsx);
    }

    #[test]
    fn parses_web_and_configuration_languages() {
        for (path, lang, source) in [
            ("index.html", Lang::Html, "<div class=\"card\">Hello</div>"),
            ("style.css", Lang::Css, ".card { color: red; }"),
            ("data.json", Lang::Json, "{\"name\": \"Ada\"}"),
            ("config.toml", Lang::Toml, "name = \"Ada\"\n"),
            ("config.yaml", Lang::Yaml, "name: Ada\n"),
            ("run.sh", Lang::Bash, "echo \"hello\"\n"),
        ] {
            assert_eq!(Lang::from_path(path), lang);
            assert_eq!(Lang::from_name(lang.name()), lang);
            let mut highlighter = SyntaxHighlighter::new(lang).unwrap();
            highlighter.parse(source);
            assert!(
                !highlighter.tree().unwrap().root_node().has_error(),
                "{path}"
            );
            assert!(!highlighter.highlight_spans(source).is_empty(), "{path}");
        }
    }

    #[test]
    fn parses_rust() {
        let mut h = SyntaxHighlighter::new(Lang::Rust).unwrap();
        h.parse("fn main() { println!(\"hi\"); }\n");
        assert!(h.tree().is_some());
        let spans = h.highlight_spans("fn main() { println!(\"hi\"); }\n");
        assert!(!spans.is_empty());
    }

    #[test]
    fn incremental_parse_keeps_tree_valid() {
        let old = "fn main() {\n    let x = 1;\n}\n";
        let new = "fn main() {\n    let x = 1;\n    // á\n    let y = x + 2;\n}\n";
        let mut h = SyntaxHighlighter::new(Lang::Rust).unwrap();
        h.parse(old);
        h.parse_changed(old, new);
        let tree = h.tree().unwrap();
        assert!(!tree.root_node().has_error());
        let spans = h.highlight_spans(new);
        assert!(spans.iter().any(|span| span.kind == HighlightKind::Comment));
    }
}
