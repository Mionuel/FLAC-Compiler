use logos::Span;

#[derive(Clone)]
pub enum Severity {
    Error,
    Warning
}

#[derive(Clone)]
// a span with a message
pub struct Label {
    pub span: Span,
    pub message: String
}

// a single diagnostic
#[derive(Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub primary_span: Label,
    // a vector since some operations may produce more than 1 error (e.g. bop)
    pub secondary_span: Vec<Label>,
    pub suggestion: Option<String>
}

// would be propagated through every component with an error
#[derive(Clone)]
pub struct Diagnostics {
    diagnostics: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self {diagnostics: Vec::new()}
    }

    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }
}

// avoids having to deal with lifetimes in Label
impl Label {
    pub fn new(span: &Span, message: String) -> Self {
        Self {
            span: span.clone(),
            message
        }
    }
}