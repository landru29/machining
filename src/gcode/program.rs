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

    pub fn to_code(&self,  comment: String, feed: f64, security_z: f64, deep: f64) -> Vec<Instruction> {
        if deep > self.deep {
            return vec![];
        }
        let mut instructions: Vec<Instruction> = vec![
            Instruction::Comment("".to_string()),
            Instruction::Comment(format!("Cutting at depth: {}/{} ", deep, self.deep)),
        ];

        let part_length = self.parts.len();
        self.parts.iter().enumerate().for_each(|(idx, part)| {
            instructions.extend(
                part.to_code(
                    format!(" | {comment} - part {}/{part_length}", idx+1), 
                    feed, 
                    security_z, 
                    Some(-deep), 
                    self.accuracy,
                ),
            );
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

        
        let routine_len = routines.len();
        routines
            .iter()
            .enumerate()
            .for_each(|(idx, routine)| {
                let deeps: Vec<f64> = match deep_per_race {
                    Some(step) if step > 0.0 => {
                        if routine.deep <= 0.0 {
                            vec![0.0]
                        } else {
                            let mut values: Vec<f64> = (0..((routine.deep / step).ceil() as usize))
                                .map(|i| ((i + 1) as f64) * step)
                                .map(|this_deep| {
                                    if this_deep > routine.deep {
                                        routine.deep
                                    } else {
                                        this_deep
                                    }
                                })
                                .collect();
                            if values.is_empty() {
                                values.push(routine.deep);
                            }
                            values
                        }
                    }
                    _ => {
                        // A depth of 0.0 means a single pass at Z=0 (surface pass).
                        vec![routine.deep.max(0.0)]
                    }
                };

            let deep_length = deeps.len();
            deeps
                .iter()
                .enumerate()
                .for_each(|(index, this_deep)| {

                    instructions.extend(
                        routine.to_code(
                            format!(" routine {}/{routine_len} - deep {}/{deep_length}", idx+1, index+1), 
                            feed, 
                            security_z, 
                            *this_deep,
                        ),
                    );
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
