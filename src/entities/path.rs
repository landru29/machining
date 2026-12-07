use dxf::Point;

use crate::entities::shape::{
    Endpoint, 
    Reversible, 
    Shape,
};

pub struct PartList(pub Vec<Shape>);

impl PartList {
    pub fn new(data: Vec<Shape>) -> Self {
        Self(data.clone())
    }
}

impl std::iter::ExactSizeIterator for PartList {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl Iterator for PartList {
    type Item = Vec<Shape>;

    // La méthode next() est requise par le trait Iterator
    fn next(&mut self) -> Option<Self::Item> {
        let mut output: Vec<Shape> = vec![];

        let element = self.0.pop()?;
        let mut element_end = element.end();
        let mut element_start = element.start();
        output.push(element);

        loop {
            let contiguous_parts = self.0
                .iter()
                .enumerate()
                .map(|(index, part)| (index, distance_to(&element_end, part)))
                .filter(|(_index, (_part, dist))| *dist == 0.0)
                .map(|(index, _)| index)
                .collect::<Vec<usize>>();

            if let Some(index) = contiguous_parts.first() {
                let mut nearest = self.0.remove(*index);

                if distance_point_to_point(&element_end, &nearest.start()) != 0.0 {
                    nearest = nearest.revert();
                }

                element_end = nearest.end();
                output.push(nearest);

            } else {
                break;
            }
        }

        loop {
            let contiguous_parts = self.0
                .iter()
                .enumerate()
                .map(|(index, part)| (index, distance_to(&element_start, part)))
                .filter(|(_index, (_part, dist))| *dist == 0.0)
                .map(|(index, _)| index)
                .collect::<Vec<usize>>();

            if let Some(index) = contiguous_parts.first() {
                let mut nearest = self.0.remove(*index);

                if distance_point_to_point(&element_start, &nearest.end()) != 0.0 {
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


pub fn get_paths(data: Vec<Shape>) -> Vec<PartList> {
    PartList::new(data).map(PartList).collect::<Vec<PartList>>()
}

fn distance_point_to_point(starting_point: &Point, other: &Point) -> f64 {
    ((starting_point.x-other.x) * (starting_point.x-other.x)
    + (starting_point.y-other.y) * (starting_point.y-other.y)
    + (starting_point.z-other.z) * (starting_point.z-other.z)).sqrt()
}

fn distance_to(starting_point: &Point, other: &Shape) -> (Shape, f64) {
    let dist_start = distance_point_to_point(starting_point, &other.start());
    let dist_end = distance_point_to_point(starting_point, &other.end());

    if dist_start<dist_end {
        (other.clone(), dist_start)
    } else {
        (other.revert(), dist_end)
    }
}