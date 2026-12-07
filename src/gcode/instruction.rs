use std::fmt;
use std::default::Default;

#[derive(Clone, Default)]
pub struct GInstruction {
    code: String,
    line_number: Option<u64>,
    x: Option<f64>,
    y: Option<f64>,
    z: Option<f64>,
    x_shift: Option<f64>,
    y_shift: Option<f64>,
    feed: Option<f64>,
    extrusion: Option<f64>,
    count: Option<u16>,
    comment: Option<String>,
}

pub enum Instruction {
    G(GInstruction),
    Comment(String),
}

impl GInstruction {
    pub fn new<S: AsRef<str>>(code: S) -> Self {
        Self {
            code: code.as_ref().to_string(),
            ..Default::default()
        }
    }

    pub fn with_x(&self, x: Option<f64>) -> Self {
        let mut output = self.clone();
        output.x = x;
        output
    }

    pub fn with_y(&self, y: Option<f64>) -> Self {
        let mut output = self.clone();
        output.y = y;
        output
    }

    pub fn with_z(&self, z: Option<f64>) -> Self {
        let mut output = self.clone();
        output.z = z;
        output
    }

    pub fn with_x_shift(&self, x_shift: Option<f64>) -> Self {
        let mut output = self.clone();
        output.x_shift = x_shift;
        output
    }

    pub fn with_y_shift(&self, y_shift: Option<f64>) -> Self {
        let mut output = self.clone();
        output.y_shift = y_shift;
        output
    }

    pub fn with_feed(&self, feed: Option<f64>) -> Self {
        let mut output = self.clone();
        output.feed = feed;
        output
    }

    pub fn with_extrusion(&self, extrusion: Option<f64>) -> Self {
        let mut output = self.clone();
        output.extrusion = extrusion;
        output
    }

    pub fn with_count(&self, count: Option<u16>) -> Self {
        let mut output = self.clone();
        output.count = count;
        output
    }

    pub fn with_line_number(&self, line_number: Option<u64>) -> Self {
        let mut output = self.clone();
        output.line_number = line_number;
        output
    }

    pub fn with_comment<S: AsRef<str>>(&self, comment: Option<S>) -> Self {
        let mut output = self.clone();
        output.comment = comment.map(|comment| comment.as_ref().to_string());
        output
    }
}


impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::G(instruction) => write!(f, "{}", instruction),
            Self::Comment(comment) => write!(f, "; {}", comment),
        }
    }
}

impl fmt::Display for GInstruction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut operands: Vec<String> = vec![];
        if let Some(line) = self.line_number {
            operands.push(format!("N{:04}", line));
        }

        operands.push(self.code.clone());

        if let Some(opt_x) = self.x {
            operands.push(format!("X{:.2}", opt_x));
        }
        if let Some(opt_y) = self.y {
            operands.push(format!("Y{:.2}", opt_y));
        }
        if let Some(opt_z) = self.z {
            operands.push(format!("Z{:.2}", opt_z));
        }
        if let Some(opt_x_shift) = self.x_shift {
            operands.push(format!("I{:.2}", opt_x_shift));
        }
        if let Some(opt_y_shift) = self.y_shift {
            operands.push(format!("J{:.2}", opt_y_shift));
        }
        if let Some(opt_feed) = self.feed {
            operands.push(format!("F{:.2}", opt_feed));
        }
        if let Some(opt_extrusion) = self.extrusion {
            operands.push(format!("E{:.2}", opt_extrusion));
        }
        if let Some(opt_revolution_count) = self.count {
            operands.push(format!("P{:?}", opt_revolution_count));
        }
        if let Some(ref comment) = self.comment {
            operands.push(format!(" ; {}", comment));
        }

        write!(f, "{}", operands.join(" "))
    }
}