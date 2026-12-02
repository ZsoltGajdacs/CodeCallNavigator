//! Preserve engine analysis failure context alongside transport errors.
use codecallnavigator::protocol::{AnalysisFailureCode, FailureDetails, TargetFailure};
use std::{error::Error, fmt};

#[derive(Debug)]
pub(crate) struct AnalysisFailure {
    pub code: Option<AnalysisFailureCode>,
    pub message: String,
    pub target: Option<TargetFailure>,
    pub details: Option<FailureDetails>,
    pub local_origin: Option<LocalFailureOrigin>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocalFailureOrigin {
    Desktop,
    EngineConnection,
}

impl LocalFailureOrigin {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop client failed",
            Self::EngineConnection => "Engine connection failed",
        }
    }

    pub(super) fn attribute(self, error: anyhow::Error) -> anyhow::Error {
        if error.is::<AnalysisFailure>() {
            return error;
        }
        AnalysisFailure {
            code: None,
            message: format!("{error:#}"),
            target: None,
            details: None,
            local_origin: Some(self),
        }
        .into()
    }
}

impl fmt::Display for AnalysisFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.code {
            write!(f, "{}: ", code.as_str())?;
        }
        f.write_str(&self.message)
    }
}

impl Error for AnalysisFailure {}
