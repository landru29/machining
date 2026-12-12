use crate::{
    entities::path::PartList, 
    gcode::instruction::{
        GInstruction, 
        Instruction,
    },
};
use super::shape::Rooter;
use std::fmt;

pub struct Program{
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn new(parts: Vec<PartList>, feed: f64, security_z: f64, z_position: Option<f64>, accuracy: f64) -> Self {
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

        parts.iter().enumerate().for_each(|(index, part) | {
            instructions.push(Instruction::Comment(format!("path # {index}")));
            instructions.extend(part.0
                .iter()
                .flat_map(|element| element.root(feed, z_position, Some(security_z), accuracy)));
        });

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
