use crate::{
    entities::{
        path::PartList, 
        shape::Endpoint,
    },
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
            Instruction::G(GInstruction::new("G90").with_comment(Some("coordinate abs"))),
            Instruction::G(GInstruction::new("G21").with_comment(Some("distances in millimeters"))),
            Instruction::G(GInstruction::new("G4").with_count(Some(1000)).with_comment(Some("wait"))),
            Instruction::Comment("".to_string()),
            Instruction::Comment("Program start".to_string()),
        ];

        for part in parts {
            // remontée de l'outil hors matière
            instructions.push(Instruction::G(GInstruction::new("G0")
                .with_z(Some(security_z))));

            // déplacement rapide jusqu'au début de la part
            if let Some(first) = part.0.first() {
                let start = first.start();
                instructions.push(Instruction::G(GInstruction::new("G0")
                    .with_x(Some(start.x))
                    .with_y(Some(start.y))));
            }

            // descente en matière
            instructions.push(Instruction::G(GInstruction::new("G1")
                .with_z(z_position)
                .with_feed(Some(feed))));

            // usinage de la part
            instructions.extend(part.0
                .iter()
                .flat_map(|element| element.root(feed, z_position, accuracy)));
        }

        instructions.push(Instruction::Comment("".to_string()));
        instructions.push(Instruction::Comment("End of program".to_string()));
        instructions.push(Instruction::G(GInstruction::new("G0").with_z(Some(security_z)).with_comment(Some("return home"))));
        instructions.push(Instruction::G(GInstruction::new("G0").with_x(Some(0.0)).with_y(Some(0.0))));

        Self { instructions }
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut line_counter: u64 = 0;

        write!(f, "{}", self.instructions
            .iter()
            .map(|instruction| match instruction {
                Instruction::G(g_instruction) => {
                    let numbered = g_instruction.with_line_number(Some(line_counter));
                    line_counter += 1;
                    numbered.to_string()
                }
                Instruction::Comment(comment) => format!("; {}", comment),
            })
            .collect::<Vec<String>>()
            .join("\n"))
    }
}
