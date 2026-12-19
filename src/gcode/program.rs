use std::fmt;

use crate::gcode::{
    code::Coder,
    instruction::{GInstruction, Instruction},
};

pub struct Program {
    instructions: Vec<Instruction>,
}

pub struct Routine {
    parts: Vec<Box<dyn Coder>>,
    deep: f64,
    accuracy: f64,
}

impl Routine {
    pub fn new(parts: Vec<Box<dyn Coder>>, deep: f64, accuracy: f64) -> Self {
        Self {
            parts,
            deep,
            accuracy,
        }
    }

    pub fn to_code(&self, deep: f64, feed: f64, security_z: f64) -> Vec<Instruction> {
        if deep > self.deep {
            return vec![];
        }
        let mut instructions: Vec<Instruction> = vec![
            Instruction::Comment("".to_string()),
            Instruction::Comment(format!("Cutting at depth: {}/{} ", deep, self.deep)),
        ];

        self.parts.iter().enumerate().for_each(|(index, part)| {
            instructions.extend(part.to_code(index, feed, security_z, Some(-deep), self.accuracy));
        });

        instructions
    }
}

impl Program {
    pub fn new(
        routines: Vec<Routine>,
        feed: f64,
        security_z: f64,
        deep_per_race: Option<f64>,
    ) -> Self {
        // starting block of instructions
        let mut instructions: Vec<Instruction> = vec![
            Instruction::Comment("Header".to_string()),
            Instruction::G(
                GInstruction::new("G90")
                    .with_comment(Some("coordinate abs")),
            ),
            Instruction::G(
                GInstruction::new("G21")
                    .with_comment(Some("distances in millimeters")),
            ),
            Instruction::G(
                GInstruction::new("G4")
                    .with_count(Some(1000))
                    .with_comment(Some("wait")),
            ),
            Instruction::G(
                GInstruction::new("G0")
                    .with_z(Some(security_z))
                    .with_comment(Some("security")),
            ),
            Instruction::Comment("".to_string()),
            Instruction::Comment("Program start".to_string()),
        ];

        let max_deep = routines
            .iter()
            .map(|routine| routine.deep)
            .fold(0.0, f64::max);

        // compute the depths to cut based on deep_per_race and deep
        let deeps: Vec<f64> = match deep_per_race {
            Some(deep_per_race) => (0..((max_deep / deep_per_race).ceil() as usize))
                .map(|i| ((i + 1) as f64) * deep_per_race)
                .map(|this_deep| if this_deep > max_deep { max_deep } else { this_deep })
                .collect(),
            None => {
                if max_deep > 0.0 {
                    vec![max_deep]
                } else {
                    vec![]
                }
            }
        };

        // for each depth, generate the instructions for all routines
        deeps.iter().for_each(|this_deep| {
            routines.iter().for_each(|routine| {
                instructions.extend(routine.to_code(*this_deep, feed, security_z));
            });
        });

        // ending block of instructions
        instructions.push(Instruction::Comment("".to_string()));
        instructions.push(Instruction::Comment("End of program".to_string()));
        instructions.push(Instruction::G(
            GInstruction::new("G0")
                .with_z(Some(security_z))
                .with_comment(Some("return home")),
        ));
        instructions.push(Instruction::G(
            GInstruction::new("G0")
                .with_x(Some(0.0))
                .with_y(Some(0.0)),
        ));

        let mut deduped: Vec<Instruction> = Vec::with_capacity(instructions.len());
        for instruction in instructions {
            if deduped.last() != Some(&instruction) {
                deduped.push(instruction);
            }
        }

        Self {
            instructions: deduped,
        }
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // let mut line_counter: u64 = 0;

        write!(f, "{}",
            self.instructions
                .iter()
                .enumerate()
                .map(|(index, instruction)| format!("{}", instruction.with_line_number(index)))
                .collect::<Vec<String>>()
                .join("\n")
        )
    }
}
