use std::fmt;

use crate::gcode::{
    code::Coder,
    instruction::{GInstruction, Instruction},
};

pub struct Program {
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn new(
        parts: Vec<Box<dyn Coder>>,
        feed: f64,
        security_z: f64,
        deep: f64,
        deep_per_race: Option<f64>,
        accuracy: f64,
    ) -> Self {
        // starting block of instructions
        let mut instructions: Vec<Instruction> = vec![
            Instruction::Comment("Header".to_string()),
            Instruction::G(
                GInstruction::new("G90")
                    .with_comment(Some("coordinate abs"))
            ),
            Instruction::G(
                GInstruction::new("G21")
                    .with_comment(Some("distances in millimeters"))
            ),
            Instruction::G(
                GInstruction::new("G4")
                    .with_count(Some(1000))
                    .with_comment(Some("wait"))
            ),
            Instruction::G(
                GInstruction::new("G0")
                    .with_z(Some(security_z))
                    .with_comment(Some("security"))
            ),
            Instruction::Comment("".to_string()),
            Instruction::Comment("Program start".to_string()),
        ];

        // compute the depths to cut based on deep_per_race and deep
        let deeps: Vec<f64> = match deep_per_race {
            Some(deep_per_race) => {
                (0..((deep / deep_per_race).ceil() as usize))
                    .map(|i| ((i+1) as f64) * deep_per_race)
                    .map(|this_deep| if this_deep>deep {
                            deep
                        } else {
                            this_deep
                        })
                    .collect()
            },
            None => vec![deep],
        };

        // for each depth, generate the instructions for all parts
        deeps
            .iter()
            .for_each(|this_deep| {
                instructions.extend(
                    vec![
                        Instruction::Comment("".to_string()),
                        Instruction::Comment(format!("Cutting at depth: {} / {}", this_deep, deep)),
                    ]
                );
                parts
                    .iter()
                    .enumerate()
                    .for_each(|(index, part) | {
                        instructions.extend(
                            part.to_code(index, feed, security_z, Some(-this_deep), accuracy)
                        );
                });
            });

        
        // ending block of instructions
        instructions.push(Instruction::Comment("".to_string()));
        instructions.push(Instruction::Comment("End of program".to_string()));
        instructions.push(Instruction::G(GInstruction::new("G0").with_z(Some(security_z)).with_comment(Some("return home"))));
        instructions.push(Instruction::G(GInstruction::new("G0").with_x(Some(0.0)).with_y(Some(0.0))));

        let mut deduped: Vec<Instruction> = Vec::with_capacity(instructions.len());
        for instruction in instructions {
            if deduped.last() != Some(&instruction) {
                deduped.push(instruction);
            }
        }

        Self { instructions: deduped }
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
