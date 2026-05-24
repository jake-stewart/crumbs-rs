//! Error type and attribute macros for attaching crumbs to results.

use std::sync::Arc;

pub use crumbs_macro::{crumb, root_crumb};

/// Result alias defaulting to [`ErrorTrail`].
pub type Result<T = (), E=ErrorTrail> = std::result::Result<T, E>;

/// Trait for attaching a crumb to an error.
pub trait AddCrumb {
    /// Appends `message` to the error, optionally marking it as the root frame.
    fn add_crumb(&mut self, message: String, root: bool);
}

/// Extension methods for attaching a crumb to a [`Result`] whose error implements [`AddCrumb`].
pub trait WithCrumb<T, E> where E: 'static + AddCrumb {
    /// Attaches `message` to the error on the `Err` path.
    fn crumb<M: Into<String>>(self, message: M) -> std::result::Result<T, E>;
    /// Attaches a lazily computed message to the error on the `Err` path.
    fn with_crumb<F: FnOnce() -> String>(self, crumb: F) -> std::result::Result<T, E>;
    /// Attaches `message` and marks it as the root frame.
    fn root_crumb<M: Into<String>>(self, message: M) -> std::result::Result<T, E>;
    /// Attaches a lazily computed message and marks it as the root frame.
    fn with_root_crumb<F: FnOnce() -> String>(self, crumb: F) -> std::result::Result<T, E>;
}

impl<T, E> WithCrumb<T, E> for std::result::Result<T, E> where E: 'static + AddCrumb {
    fn crumb<M: Into<String>>(self, message: M) -> std::result::Result<T, E> {
        match self {
            Ok(result) => Ok(result),
            Err(mut e) => {
                e.add_crumb(message.into(), false);
                Err(e)
            }
        }
    }

    fn with_crumb<F: FnOnce() -> String>(self, crumb: F) -> std::result::Result<T, E> {
        match self {
            Ok(result) => Ok(result),
            Err(mut e) => {
                e.add_crumb(crumb(), false);
                Err(e)
            }
        }
    }

    fn root_crumb<M: Into<String>>(self, message: M) -> std::result::Result<T, E> {
        match self {
            Ok(result) => Ok(result),
            Err(mut e) => {
                e.add_crumb(message.into(), true);
                Err(e)
            }
        }
    }

    fn with_root_crumb<F: FnOnce() -> String>(self, crumb: F) -> std::result::Result<T, E> {
        match self {
            Ok(result) => Ok(result),
            Err(mut e) => {
                e.add_crumb(crumb(), true);
                Err(e)
            }
        }
    }
}

/// Error carrying a single message string.
#[derive(Debug)]
pub struct SimpleError {
    msg: String,
}

impl SimpleError {
    /// Creates a [`SimpleError`] from `msg`.
    pub fn new<M: Into<String>>(msg: M) -> Self {
        SimpleError { msg: msg.into() }
    }
}

impl std::fmt::Display for SimpleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl std::error::Error for SimpleError {}

/// Returns early from the enclosing function with a [`SimpleError`] built from a literal or `format!` arguments.
#[macro_export]
macro_rules! fail {
    ($reason:literal) => {
        Err($crate::SimpleError::new($reason))?
    };
    ($fmt:expr, $($arg:tt)*) => {
        Err($crate::SimpleError::new(format!($fmt, $($arg)*)))?
    };
}

/// One crumb attached to a [`ErrorTrail`].
#[derive(Clone)]
pub struct CrumbItem {
    message: String,
    root: bool,
}

/// Wraps any [`std::error::Error`] with a stack of crumbs.
#[derive(Clone)]
pub struct ErrorTrail {
    source: Arc<dyn std::error::Error + Send + Sync>,
    crumbs: Vec<CrumbItem>,
}

impl AddCrumb for ErrorTrail {
    fn add_crumb(&mut self, message: String, root: bool) {
        self.crumbs.push(CrumbItem { message, root });
    }
}

impl ErrorTrail {
    fn format(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.crumbs.is_empty() {
            return write!(f, "{}", self.source);
        }
        let root_index = self.crumbs.iter().position(|x| x.root).unwrap_or(self.crumbs.len() - 1);
        let trail = &self.crumbs[..=root_index];
        let innermost_failed = trail.last().unwrap().message.clone() + " failed";
        let joined = trail.iter().rev().enumerate()
            .map(|(i, item)| {
                if i == 0 {
                    innermost_failed.as_str()
                }
                else {
                    item.message.as_str()
                }
            })
            .collect::<Vec<&str>>()
            .join(": ");
        write!(f, "{}: {}", joined, self.source)
    }
}

impl std::fmt::Debug for ErrorTrail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.format(f)
    }
}

impl std::fmt::Display for ErrorTrail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.format(f)
    }
}

impl<T> From<T> for ErrorTrail
    where T: std::error::Error + Send + Sync + 'static
{
    fn from(source: T) -> Self {
        ErrorTrail {
            crumbs: Vec::new(),
            source: Arc::new(source),
        }
    }
}
