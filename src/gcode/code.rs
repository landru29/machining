use crate::{
    entities::path::PartList,
    gcode::{
        instruction::{GInstruction, Instruction},
        shape::{Rooter, wrap_path},
    },
    geometry::surface::Surface,
};

pub trait Coder {
    fn to_code(
        &self,
        index: usize,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        accuracy: f64,
    ) -> Vec<Instruction>;
}

impl Coder for PartList {
    fn to_code(
        &self,
        index: usize,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        accuracy: f64,
    ) -> Vec<Instruction> {
        let mut instructions: Vec<Instruction> =
            vec![Instruction::Comment(format!("path # {index}"))];

        instructions.extend(wrap_path(
            self,
            self.root(feed, z_position, accuracy),
            feed,
            z_position,
            Some(security_z),
            false,
        ));

        instructions
    }
}

impl Coder for Surface {
    fn to_code(
        &self,
        index: usize,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        accuracy: f64,
    ) -> Vec<Instruction> {
        // Spirale rectangulaire en sens horaire, avec le moins d'instructions
        // possible: quatre G1 par tour. Le dernier côté est prolongé du pas
        // d'écartement, ce qui place directement la machine au coin de départ
        // du tour suivant sans mouvement de raccordement supplémentaire.
        let mut instructions: Vec<Instruction> =
            vec![Instruction::Comment(format!("surface # {index}"))];

        let (box_min_x, box_min_y) = (self.rect.x, self.rect.y);
        let (box_max_x, box_max_y) = (
            box_min_x + self.rect.width.abs(),
            box_min_y + self.rect.height.abs(),
        );
        let center_x = (box_min_x + box_max_x) / 2.0;
        let center_y = (box_min_y + box_max_y) / 2.0;

        let step_over = if self.step_over > 0.0 {
            self.step_over
        } else if accuracy > 0.0 {
            accuracy
        } else {
            1.0
        };

        // Première passe: une bande centrée qui couvre déjà le grand côté,
        // comme dans l'algorithme de référence.
        let diff = self.rect.width.abs() - self.rect.height.abs();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = if diff > 0.0 {
            (
                center_x - diff / 2.0,
                center_y - step_over / 2.0,
                center_x + diff / 2.0,
                center_y + step_over / 2.0,
            )
        } else {
            (
                center_x - step_over / 2.0,
                center_y + diff / 2.0 - step_over / 2.0,
                center_x + step_over / 2.0,
                center_y - diff / 2.0 + step_over / 2.0,
            )
        };
        min_x = min_x.max(box_min_x);
        min_y = min_y.max(box_min_y);
        max_x = max_x.min(box_max_x);
        max_y = max_y.min(box_max_y);

        instructions.extend([
            Instruction::G(
                GInstruction::new("G0")
                    .with_z(Some(security_z))
                    .with_comment(Some("ensure security")),
            ),
            Instruction::G(
                GInstruction::new("G0")
                    .with_x(Some(min_x))
                    .with_y(Some(min_y))
                    .with_comment(Some("goto start of path")),
            ),
            Instruction::G(
                GInstruction::new("G1")
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_comment(Some("tool down")),
            ),
        ]);

        loop {
            // Haut, droite, bas, puis prolongation du bas vers le coin du
            // tour suivant. Quatre mouvements, aucun raccordement superflu.
            let next_min_x = (min_x - step_over).max(box_min_x);
            for (x, y) in [
                (min_x, max_y),
                (max_x, max_y),
                (max_x, min_y),
                (next_min_x, min_y),
            ] {
                instructions.push(Instruction::G(
                    GInstruction::new("G1")
                        .with_x(Some(x))
                        .with_y(Some(y))
                        .with_z(z_position)
                        .with_feed(Some(feed)),
                ));
            }

            // Le rectangle courant est tracé avant d'être agrandi: le dernier
            // tour couvre donc exactement les quatre bords de la surface.
            if min_x == box_min_x && min_y == box_min_y && max_x == box_max_x && max_y == box_max_y
            {
                break;
            }

            min_x = next_min_x;
            min_y = (min_y - step_over).max(box_min_y);
            max_x = (max_x + step_over).min(box_max_x);
            max_y = (max_y + step_over).min(box_max_y);
        }

        // Fermeture du périmètre: retour au premier point du dernier tour.
        instructions.push(Instruction::G(
            GInstruction::new("G1")
                .with_x(Some(min_x))
                .with_y(Some(max_y))
                .with_z(z_position)
                .with_feed(Some(feed)),
        ));

        instructions.push(Instruction::G(
            GInstruction::new("G0")
                .with_z(Some(security_z))
                .with_comment(Some("security")),
        ));

        instructions
    }
}
