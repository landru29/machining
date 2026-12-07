use std::path::Path;

use anyhow::Result;
use dxf::{Drawing, entities};

use crate::entities::shape::{RShape, Shape};




pub fn load_file(filename: impl AsRef<Path>, optional_layers: &Option<Vec<String>>) -> Result<Vec<Shape>>{
    let drawing = Drawing::load_file(filename)?;

    let mut output: Vec<Shape> = vec![];

    for e in drawing.entities() {
        if let Some(layers) = optional_layers
            && !layers.contains(&e.common.layer) {
                continue;
            }
        match e.specific {
            entities::EntityType::Line(ref line) => output.push(Shape::Line(RShape::new(line.clone()))),
            entities::EntityType::Spline(ref spline) => output.push(Shape::Spline(RShape::new(spline.clone()))),
            entities::EntityType::Polyline(ref polyline) => output.push(Shape::Polyline(RShape::new(polyline.clone()))),
            entities::EntityType::LwPolyline(ref polyline) => output.push(Shape::LwPolyline(RShape::new(polyline.clone()))),
            entities::EntityType::Vertex(ref vertex) => output.push(Shape::Vertex(RShape::new(vertex.clone()))),
            entities::EntityType::Arc(ref arc) => output.push(Shape::Arc(RShape::new(arc.clone()))),
            entities::EntityType::Circle(ref circle) => output.push(Shape::Circle(RShape::new(circle.clone()))),
            entities::EntityType::MLine(ref line) => output.push(Shape::MLine(RShape::new(line.clone()))),
            _ => {}
        };
    }

    Ok(output)
}