use logos::Span;

pub enum Severity {
    Error,
    Warning
}

// a span with a message
pub struct Label {
    pub span: Span,
    pub message: String
}

pub struct Diagnostic {
    pub severity: Severity,
    pub primary_span: Label,
    pub secondary_span: Vec<Label>,
    pub suggestion: Option<String>
}

// would be propagated through every component with an error
pub struct Diagnostics {
    diagnostics: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self {diagnostics: Vec::new()}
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