//! CLI errors and their exit codes.

use std::fmt;

/// Exit code for usage and input errors (bad arguments, paths, non-UTF-8 input).
pub const EXIT_USAGE: u8 = 2;
/// Exit code for internal errors (the parser or output failed, not the input).
pub const EXIT_INTERNAL: u8 = 3;

/// An error that ends the command.
#[derive(Debug)]
pub enum CliError {
    /// The user's arguments or input are wrong: exit 2.
    Usage(anyhow::Error),
    /// Invarix itself failed: exit 3.
    Internal(anyhow::Error),
}

impl CliError {
    /// A usage error with `message`.
    pub fn usage(message: impl fmt::Display) -> Self {
        Self::Usage(anyhow::anyhow!("{message}"))
    }

    /// An internal error wrapping `error` with `context`.
    pub fn internal(context: &str, error: impl Into<anyhow::Error>) -> Self {
        Self::Internal(error.into().context(context.to_owned()))
    }

    /// The process exit code for this error.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => EXIT_USAGE,
            Self::Internal(_) => EXIT_INTERNAL,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(e) | Self::Internal(e) => write!(f, "{e:#}"),
        }
    }
}

impl std::error::Error for CliError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes() {
        assert_eq!(CliError::usage("bad").exit_code(), 2);
        let io = std::io::Error::other("disk on fire");
        let internal = CliError::internal("cannot write output", io);
        assert_eq!(internal.exit_code(), 3);
        assert_eq!(internal.to_string(), "cannot write output: disk on fire");
    }
}
