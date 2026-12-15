use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BadalError {
    #[error("invalid temperature: {0}")]
    InvalidTemperature(String),
    #[error("invalid pressure: {0}")]
    InvalidPressure(String),
    #[error("invalid humidity: {0}")]
    InvalidHumidity(String),
    #[error("invalid altitude: {0}")]
    InvalidAltitude(String),
    #[error("computation error: {0}")]
    ComputationError(String),
    #[error("invalid parameter: {0}")]
    InvalidParameter(String),
}

pub type Result<T> = std::result::Result<T, BadalError>;

/// hisab solver failures (no convergence, no bracketing root, …) surface as
/// [`BadalError::ComputationError`].
impl From<hisab::HisabError> for BadalError {
    fn from(e: hisab::HisabError) -> Self {
        Self::ComputationError(format!("hisab: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        let e = BadalError::InvalidTemperature("below absolute zero".into());
        assert!(e.to_string().contains("below absolute zero"));
    }

    #[test]
    fn invalid_parameter_display() {
        let e = BadalError::InvalidParameter("dt must be finite".into());
        assert_eq!(e.to_string(), "invalid parameter: dt must be finite");
    }

    #[test]
    fn hisab_error_converts() {
        let e: BadalError = hisab::HisabError::ZeroSteps.into();
        assert!(matches!(e, BadalError::ComputationError(_)));
        assert!(e.to_string().starts_with("computation error: hisab:"));
    }

    #[test]
    fn result_type() {
        let ok: Result<f64> = Ok(1.0);
        assert!(ok.is_ok());
    }
}
