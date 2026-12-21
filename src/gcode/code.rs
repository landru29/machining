use crate::{
    entities::path::PartList, gcode::{
        instruction::{
            GInstruction, 
            Instruction,
        },
        shape::{
            Rooter, 
            wrap_path,
        },
    }, 
    geometry::{
        rectangle::Rectangle, 
        surface::{
            Surface, 
            SurfaceType,
        },
    },
};

pub trait Coder {
    fn to_code(
        &self,
        comment: String,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        accuracy: f64,
    ) -> Vec<Instruction>;
}

impl Coder for PartList {
    fn to_code(
        &self,
        comment: String,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        accuracy: f64,
    ) -> Vec<Instruction> {
        let mut instructions: Vec<Instruction> =
            vec![Instruction::Comment(format!("free shape {comment}"))];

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
        comment: String,
        feed: f64,
        security_z: f64,
        z_position: Option<f64>,
        _accuracy: f64,
    ) -> Vec<Instruction> {
        match &self.geometry {
            SurfaceType::Rectangle(rect) => rect_surface(
                rect,
                self.step_over,
                comment,
                feed,
                security_z,
                z_position,
            ),
            SurfaceType::Ring(ring) => ring_surface(
                ring.min_radius,
                ring.max_radius,
                self.step_over,
                comment,
                feed,
                security_z,
                z_position,
            ),
        }
    }
}


fn rect_surface(
    rect: &Rectangle,
    step_over: f64,
    comment: String,
    feed: f64,
    security_z: f64,
    z_position: Option<f64>,
) -> Vec<Instruction> {
    // Clockwise rectangular spiral, with as few instructions as possible:
    // four G1 moves per loop. The last side is extended by the stepover,
    // which places the machine directly at the starting corner of the next
    // loop without an extra linking move.
    let mut instructions: Vec<Instruction> =
        vec![Instruction::Comment(format!("rect surface {comment}"))];

    let (box_min_x, box_min_y) = (rect.x, rect.y);
    let (box_max_x, box_max_y) = (
        box_min_x + rect.width.abs(),
        box_min_y + rect.height.abs(),
    );
    let center_x = (box_min_x + box_max_x) / 2.0;
    let center_y = (box_min_y + box_max_y) / 2.0;

    // First pass: a centered band that already covers the long side, as in
    // the reference algorithm.
    let diff = rect.width.abs() - rect.height.abs();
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
        // Top, right, bottom, then extend the bottom toward the starting
        // corner of the next loop. Four moves, no extra linking move.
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

        // The current rectangle is cut before being expanded, so the final
        // loop covers exactly the four edges of the surface.
        if min_x == box_min_x && min_y == box_min_y && max_x == box_max_x && max_y == box_max_y
        {
            break;
        }

        min_x = next_min_x;
        min_y = (min_y - step_over).max(box_min_y);
        max_x = (max_x + step_over).min(box_max_x);
        max_y = (max_y + step_over).min(box_max_y);
    }

    // Close the perimeter: return to the first point of the last loop.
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



fn ring_surface(
    min_radius: f64,
    max_radius: f64,
    step_over: f64,
    comment: String,
    feed: f64,
    security_z: f64,
    z_position: Option<f64>,
) -> Vec<Instruction> {
    // Pseudo spiral made of circular arcs only: each ring is a full circle
    // cut as two half arcs, and a small half arc links the end of a ring to
    // the start of the next, wider one. All arcs are clockwise (G2).
    let mut instructions: Vec<Instruction> =
        vec![Instruction::Comment(format!("ring surface: {comment}"))];

    // Radii are distances, so normalize their sign and order.
    let min_radius = min_radius.abs().min(max_radius.abs());
    let max_radius = max_radius.abs();

    // A non-positive stepover cannot grow the spiral; use the full radial
    // range instead so the loop always terminates.
    let step = if step_over > 0.0 {
        step_over
    } else {
        max_radius - min_radius
    };
    let mut radius = min_radius;

    instructions.extend([
        Instruction::G(
            GInstruction::new("G0")
                .with_z(Some(security_z))
                .with_comment(Some("ensure security")),
        ),
        Instruction::G(
            GInstruction::new("G0")
                .with_x(Some(radius))
                .with_y(Some(0.0))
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
        // Two half arcs around the origin make one complete circle. I/J are
        // relative to the current point, as in the circle rooter.
        if radius > 0.0 {
            for end_x in [-radius, radius] {
                instructions.push(Instruction::G(
                    GInstruction::new("G2")
                        .with_x(Some(end_x))
                        .with_y(Some(0.0))
                        .with_z(z_position)
                        .with_feed(Some(feed))
                        .with_x_shift(Some(if end_x < 0.0 { -radius } else { radius }))
                        .with_y_shift(Some(0.0)),
                ));
            }
        }

        // The last ring is exactly max_radius, even when the remaining radial
        // distance is smaller than the stepover.
        if radius >= max_radius {
            break;
        }

        let next_radius = (radius + step).min(max_radius);

        // Half circle centered halfway between the two radii: it starts at
        // (radius, 0) and ends at (next_radius, 0), staying inside the band.
        let shift = (next_radius - radius) / 2.0;
        instructions.push(Instruction::G(
            GInstruction::new("G2")
                .with_x(Some(next_radius))
                .with_y(Some(0.0))
                .with_z(z_position)
                .with_feed(Some(feed))
                .with_x_shift(Some(shift))
                .with_y_shift(Some(0.0)),
        ));

        radius = next_radius;
    }

    instructions.push(Instruction::G(
        GInstruction::new("G0")
            .with_z(Some(security_z))
            .with_comment(Some("security")),
    ));

    instructions
}
