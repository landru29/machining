use dxf::{Point, entities::{self, Vertex}};

use crate::entities::shape::{Endpoint, RShape, Shape};
use super::instruction::{Instruction, GInstruction};

pub trait Rooter {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction>;
}

pub trait InvertedRooter {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction>;
}


impl<T: Clone + Endpoint + Rooter + InvertedRooter> Rooter for RShape<T> {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        if self.reversed {
            self.shape.invert_root(feed, z_position, security_z, accuracy)
        } else {
            self.shape.root(feed, z_position, security_z, accuracy)
        }
    }
}

impl<T: Clone + Endpoint + Rooter + InvertedRooter> InvertedRooter for RShape<T> {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        if self.reversed {
            self.shape.root(feed, z_position, security_z, accuracy)
        } else {
            self.shape.invert_root(feed, z_position, security_z, accuracy)
        }
    }
}


impl Rooter for entities::Line {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.end();
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))),
            ],
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Line {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.start();
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))),
            ],
            feed,
            z_position,
            security_z,
            true,
        )
    }
}


/// Points par lesquels passe réellement la spline : les fit points,
/// ou à défaut les points de contrôle.
fn spline_points(spline: &entities::Spline, accuracy: f64) -> Vec<Point> {
    if spline.fit_points.is_empty() {
        return spline.control_points.clone();
    }

    let mut points = spline.fit_points.clone();

    // le tracé doit partir de start() et arriver à end() (cf. Endpoint)
    // pour s'enchaîner correctement avec les autres formes
    if !spline.control_points.is_empty() {
        let start = spline.start();
        let end = spline.end();

        if !points.first().is_some_and(|point| same_position(point, &start, accuracy)) {
            points.insert(0, start);
        }
        if !points.last().is_some_and(|point| same_position(point, &end, accuracy)) {
            points.push(end);
        }
    }

    points
}

fn same_position(a: &Point, b: &Point, accuracy: f64) -> bool {
    (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y) < accuracy
}

/// Cercle passant par trois points : renvoie son centre et le sens de
/// rotation (true = horaire) pour aller du second au troisième point,
/// ou None si les points sont quasi alignés.
fn arc_through(a: &Point, b: &Point, c: &Point) -> Option<(Point, bool)> {
    let ab_x = b.x - a.x;
    let ab_y = b.y - a.y;
    let bc_x = c.x - b.x;
    let bc_y = c.y - b.y;

    let cross = ab_x * bc_y - ab_y * bc_x;
    let ab_norm = (ab_x * ab_x + ab_y * ab_y).sqrt();
    let bc_norm = (bc_x * bc_x + bc_y * bc_y).sqrt();

    // segments nuls ou quasi alignés : arc inexploitable, ligne droite
    if ab_norm == 0.0 || bc_norm == 0.0 || cross.abs() < 1e-3 * ab_norm * bc_norm {
        return None;
    }

    let d = 2.0 * cross;
    let a2 = a.x * a.x + a.y * a.y;
    let b2 = b.x * b.x + b.y * b.y;
    let c2 = c.x * c.x + c.y * c.y;

    let center = Point {
        x: (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d,
        y: (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d,
        z: 0.0,
    };

    Some((center, cross < 0.0))
}

fn root_through(points: &[Point], feed: f64, z_position: Option<f64>) -> Vec<Instruction> {
    points
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, point)| {
            let previous = &points[index - 1];
            let before_previous = index.checked_sub(2).and_then(|i| points.get(i));

            let instruction = match before_previous.and_then(|before| arc_through(before, previous, point)) {
                // pas assez de recul ou points alignés : ligne droite
                None => GInstruction::new("G1"),
                Some((center, clockwise)) => GInstruction::new(if clockwise { "G2" } else { "G3" })
                    .with_x_shift(Some(center.x - previous.x))
                    .with_y_shift(Some(center.y - previous.y)),
            };

            Instruction::G(instruction
                .with_x(Some(point.x))
                .with_y(Some(point.y))
                .with_z(z_position)
                .with_feed(Some(feed)))
        })
        .collect()
}

impl Rooter for entities::Spline {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        wrap_path(
            self,
            root_through(&spline_points(self, accuracy), feed, z_position),
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Spline {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        let mut points = spline_points(self, accuracy);
        points.reverse();
        wrap_path(
            self,
            root_through(&points, feed, z_position),
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::Polyline {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        wrap_path(
            self,
            self
            .vertices()
            .map(|vertex| 
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(vertex.location.x))
                    .with_y(Some(vertex.location.y))
                    .with_z(z_position)
                    .with_feed(Some(feed)))
            )
            .collect::<Vec<Instruction>>(),
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Polyline {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let mut vertices = self.vertices().collect::<Vec<&Vertex>>();
        vertices.reverse();
        wrap_path(
            self,
            vertices
            .iter()
            .map(|vertex| 
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(vertex.location.x))
                    .with_y(Some(vertex.location.y))
                    .with_z(z_position)
                    .with_feed(Some(feed)))
            )
            .collect::<Vec<Instruction>>(),
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::LwPolyline {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        wrap_path(
            self,
            self
            .vertices
            .iter()
            .map(|vertex| 
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(vertex.x))
                    .with_y(Some(vertex.y))
                    .with_z(z_position)
                    .with_feed(Some(feed)))
            )
            .collect::<Vec<Instruction>>(),
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::LwPolyline {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let mut vertices = self.vertices.clone();
        vertices.reverse();
        
        wrap_path(
            self,
            vertices
                .iter()
                .map(|vertex|
                    Instruction::G(GInstruction::new("G1")
                        .with_x(Some(vertex.x))
                        .with_y(Some(vertex.y))
                        .with_z(z_position)
                        .with_feed(Some(feed)))
                )
                .collect::<Vec<Instruction>>(),
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::Vertex {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.end();
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))),
            ],
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Vertex {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.start();
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G1")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))),
            ],
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::Arc {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let (start, end) = (self.start(), self.end());
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G3")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-start.x))
                    .with_y_shift(Some(self.center.y-start.y))),
            ],
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Arc {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let (start, end) = (self.end(), self.start());
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G2")
                    .with_x(Some(end.x))
                    .with_y(Some(end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-start.x))
                    .with_y_shift(Some(self.center.y-start.y))),
            ],
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::Circle {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let start = self.start();
        let half_end = Point {
            x: self.center.x + self.radius,
            y: self.center.y,
            z: 0.0,
        };
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G2")
                    .with_x(Some(half_end.x))
                    .with_y(Some(half_end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-start.x))
                    .with_y_shift(Some(self.center.y-start.y))),
                Instruction::G(GInstruction::new("G2")
                    .with_x(Some(start.x))
                    .with_y(Some(start.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-half_end.x))
                    .with_y_shift(Some(self.center.y-half_end.y)))
            ],
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::Circle {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let start = self.start();
        let half_end = Point {
            x: self.center.x + self.radius,
            y: self.center.y,
            z: 0.0,
        };
        wrap_path(
            self,
            vec![
                Instruction::G(GInstruction::new("G3")
                    .with_x(Some(half_end.x))
                    .with_y(Some(half_end.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-start.x))
                    .with_y_shift(Some(self.center.y-start.y))),
                Instruction::G(GInstruction::new("G3")
                    .with_x(Some(start.x))
                    .with_y(Some(start.y))
                    .with_z(z_position)
                    .with_feed(Some(feed))
                    .with_x_shift(Some(self.center.x-half_end.x))
                    .with_y_shift(Some(self.center.y-half_end.y)))
            ],
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for entities::MLine {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.end();
        wrap_path(
            self,
            vec![Instruction::G(GInstruction::new("G1")
                .with_x(Some(end.x))
                .with_y(Some(end.y))
                .with_z(z_position)
                .with_feed(Some(feed)))
            ],
            feed,
            z_position,
            security_z,
            false,
        )
    }
}

impl InvertedRooter for entities::MLine {
    fn invert_root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, _accuracy: f64) -> Vec<Instruction> {
        let end = self.start();
        wrap_path(
            self,
            vec![Instruction::G(GInstruction::new("G1")
                .with_x(Some(end.x))
                .with_y(Some(end.y))
                .with_z(z_position)
                .with_feed(Some(feed)))
            ],
            feed,
            z_position,
            security_z,
            true,
        )
    }
}



impl Rooter for Shape {
    fn root(&self, feed: f64, z_position: Option<f64>, security_z: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        match self {
            Shape::Line(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::Spline(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::Polyline(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::LwPolyline(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::Vertex(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::Arc(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::Circle(elt) => elt.root(feed, z_position, security_z, accuracy),
            Shape::MLine(elt) => elt.root(feed, z_position, security_z, accuracy),
        }
    }
}

fn wrap_path<E: Endpoint>(endpoint: &E, instructions: Vec<Instruction>, feed: f64, z_position: Option<f64>, security_z: Option<f64>, inverted: bool) -> Vec<Instruction> {
    let start = if inverted {
        endpoint.start()
    } else {
        endpoint.end()
    };
    vec![
        Instruction::G(
            GInstruction::new("G0")
                .with_z(security_z)
                .with_comment(Some("ensure security"))
        ),
        Instruction::G(
            GInstruction::new("G0")
                .with_x(Some(start.x))
                .with_y(Some(start.y))
                .with_comment(Some("goto start of path"))
        ),
        Instruction::G(
            GInstruction::new("G1")
                .with_z(z_position)
                .with_feed(Some(feed))
                .with_comment(Some("tool down"))
        ),
    ]
    .into_iter()
    .chain(instructions)
    .chain(vec![
        Instruction::G(
            GInstruction::new("G0")
                .with_z(security_z)
                .with_comment(Some("security"))
        ),
    ])
    .collect()
}