use std::fmt;
pub type Result<T> = std::result::Result<T, ShellError>;

pub struct Success {
    pub output: String,
}

impl Success {
    pub fn ok() -> Self {
        Self {
            output: "".to_string(),
        }
    }

    pub fn ok_output(output: String) -> Self {
        Success { output }
    }
}

impl fmt::Display for Success {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.output)
    }
}

#[derive(Debug)]
pub struct ShellError {
    pub exit_code: i32,
    msg: Option<String>,
}

impl ShellError {
    pub fn err(exit_code: i32) -> Self {
        Self {
            exit_code,
            msg: None,
        }
    }

    pub fn err_msg(exit_code: i32, msg: String) -> Self {
        Self {
            exit_code,
            msg: Some(msg),
        }
    }
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.msg {
            Some(msg) => write!(f, "{}", msg),
            None => Ok(()),
        }
    }
}

impl From<std::io::Error> for ShellError {
    fn from(value: std::io::Error) -> Self {
        ShellError::err_msg(1, format!("{}", value))
    }
}
