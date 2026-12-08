use crate::source_map::SourceMap;
use colored::Colorize;
use logos::Span;
use std::fmt;
use std::fmt::{Display, Formatter};

#[derive(Clone)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub enum Suggestion {
    Note(String),
    Help(String)
}

impl Display for Suggestion {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (tag, msg) = match self {
            Suggestion::Note(msg) => ("[note]".white().bold(), msg),
            Suggestion::Help(msg) => ("[help]".cyan().bold(), msg),
        };

        write!(f, "{tag} {}", msg.trim())
    }
}


impl Display for Severity {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
        }
    }
}

#[derive(Clone)]
// a span with a message
pub struct Label {
    pub span: Span,
    pub message: String,
}

impl Label {
    fn format_srcmap(&self, source_map: &SourceMap) -> String {
        let (line, col) = source_map.get_span_location(&self.span);
        format!("{}:{}: {}", line, col, self.message.trim())
    }
}

// a single diagnostic
#[derive(Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub primary_span: Label,
    // a vector since some operations may produce more than 1 error (e.g. bop)
    pub secondary_span: Vec<Label>,
    pub suggestion: Option<Suggestion>,
}

// would be propagated through every component with an error
#[derive(Clone)]
pub struct Diagnostics {
    diagnostics: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
        }
    }

    pub fn push(&mut self, diagnostic: Diagnostic) {
        if self.diagnostics.last().is_some_and(|last| last.primary_span.span.start == diagnostic.primary_span.span.start) {
            return;
        }
        self.diagnostics.push(diagnostic);
    }

    pub fn last(&self) -> Option<&Diagnostic> {
        self.diagnostics.last()
    }

    pub fn has_errors(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    pub fn print(&self, source_map: &SourceMap) {
        for diag in &self.diagnostics {

            let (line,col) = source_map.get_span_location(&diag.primary_span.span);
            let line_text = source_map.get_line(line);
            let severity = diag.severity.to_string();

            eprintln!(
                "[{}] at line {}:{}",
                severity.red().bold(),
                line,
                col
            );

            eprintln!(
                "{:>3}| {}",
                line,
                line_text
            );

            eprintln!(
                "   | {}{} {}",
                " ".repeat(col-1),
                "^".red().bold(),
                diag.primary_span.message.trim()
            );

            for label in &diag.secondary_span {
                eprintln!(
                    "  {}: {}",
                    "note".white().bold(),
                    label.format_srcmap(source_map)
                );
            }

            if let Some(suggestion) = &diag.suggestion {
                eprintln!("{suggestion}");
            }
        }
    }
}

// avoids having to deal with lifetimes in Label
impl Label {
    pub fn new(span: &Span, message: String) -> Self {
        Self {
            span: span.clone(),
            message,
        }
    }
}
