use dxf::Point;

use crate::{entities::shape::{
    Endpoint, 
    Reversible, 
    Shape,
}, gcode::{instruction::Instruction, shape::Rooter}};

pub struct PartList(pub Vec<Shape>);

impl PartList {
    pub fn new(data: Vec<Shape>) -> Self {
        Self(data.clone())
    }

    pub fn iter(&self, accuracy: f64) -> PartListIterator {
        PartListIterator {
            parts: self.0.clone(),
            accuracy,
        }
    }
}

pub struct PartListIterator {
    parts: Vec<Shape>,
    accuracy: f64
}

impl std::iter::ExactSizeIterator for PartListIterator {
    fn len(&self) -> usize {
        self.parts.len()
    }
}

impl Iterator for PartListIterator {
    type Item = Vec<Shape>;

    // La méthode next() est requise par le trait Iterator
    fn next(&mut self) -> Option<Self::Item> {
        let mut output: Vec<Shape> = vec![];

        let element = self.parts.pop()?;
        let mut element_end = element.end();
        let mut element_start = element.start();
        output.push(element);

        loop {
            let contiguous_parts = self.parts
                .iter()
                .enumerate()
                .map(|(index, part)| (index, distance_to(&element_end, part)))
                .filter(|(_index, (_part, dist))| dist.is_some_and(|dist| dist < self.accuracy))
                .map(|(index, _)| index)
                .collect::<Vec<usize>>();

            if let Some(index) = contiguous_parts.first() {
                let mut nearest = self.parts.remove(*index);

                if !same_position(&element_end, &nearest.start(), self.accuracy) {
                    nearest = nearest.revert();
                }

                element_end = nearest.end();
                output.push(nearest);

            } else {
                break;
            }
        }

        loop {
            let contiguous_parts = self.parts
                .iter()
                .enumerate()
                .map(|(index, part)| (index, distance_to(&element_start, part)))
                .filter(|(_index, (_part, dist))| dist.is_some_and(|dist| dist < self.accuracy))
                .map(|(index, _)| index)
                .collect::<Vec<usize>>();

            if let Some(index) = contiguous_parts.first() {
                let mut nearest = self.parts.remove(*index);

                if !same_position(&element_start, &nearest.end(), self.accuracy) {
                    nearest = nearest.revert();
                }

                element_start = nearest.start();
                output.insert(0,nearest);

            } else {
                break;
            }
        }

        Some(output)
    }
}

impl Endpoint for PartList {
    fn start(&self) -> Option<Point> {
        self.0.first().and_then(|first| first.start())
    }

    fn end(&self) -> Option<Point> {
        self.0.last().and_then(|last| last.end())
    }
}

impl Rooter for PartList {
    fn root(&self, feed: f64, z_position: Option<f64>, accuracy: f64) -> Vec<Instruction> {
        self.0
            .iter()
            .flat_map(|element| {
             element.root(feed, z_position, accuracy)
            })
            .collect()
    }
}

pub fn get_paths(data: Vec<Shape>, accuracy: f64) -> Vec<PartList> {
    PartList::new(data).iter(accuracy).map(PartList).collect::<Vec<PartList>>()
}

fn distance_point_to_point(starting_point: &Point, other: &Point) -> f64 {
    ((starting_point.x-other.x) * (starting_point.x-other.x)
    + (starting_point.y-other.y) * (starting_point.y-other.y)
    + (starting_point.z-other.z) * (starting_point.z-other.z)).sqrt()
}

fn same_position(starting_point: &Option<Point>, other: &Option<Point>, accuracy: f64) -> bool {
    match (starting_point, other) {
        (Some(a), Some(b)) => distance_point_to_point(a, b) < accuracy,
        _ => false,
    }
}

fn distance_to(starting_point: &Option<Point>, other: &Shape) -> (Shape, Option<f64>) {
    let dist_start = other.start().and_then(|point| starting_point.as_ref().map(|start| distance_point_to_point(start, &point)));
    let dist_end = other.end().and_then(|point| starting_point.as_ref().map(|start| distance_point_to_point(start, &point)));

    match (dist_start, dist_end) {
        (Some(dist_start), Some(dist_end)) if dist_start < dist_end => (other.clone(), Some(dist_start)),
        (Some(_), Some(dist_end)) => (other.revert(), Some(dist_end)),
        _ => (other.clone(), None),
    }
}