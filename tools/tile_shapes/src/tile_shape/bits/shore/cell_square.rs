use map_class::Zoom;
use tiles::GridAxis;
use tiles::TileId;

use crate::WorldPoint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Inside,
    Edge,
    Outside,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellSquare {
    corner: WorldPoint,
    zoom: Zoom,
    world: [WorldPoint; 3],
}

impl CellSquare {
    pub const SIDE: f64 = WorldPoint::EXTENT;
    const AROUND: f64 = 4.0 * Self::SIDE;
    const HALF: f64 = Self::SIDE / 2.0;
    const ON_EDGE: f64 = 1e-6 * Self::SIDE;
    const CORNERS: [WorldPoint; 4] = [
        WorldPoint::new(0.0, 0.0),
        WorldPoint::new(Self::SIDE, 0.0),
        WorldPoint::new(Self::SIDE, Self::SIDE),
        WorldPoint::new(0.0, Self::SIDE),
    ];

    #[must_use]
    pub fn of_cell(cell: TileId) -> CellSquare {
        let column = cell.index_along(GridAxis::Across);
        let row = cell.index_along(GridAxis::Down);
        CellSquare {
            corner: WorldPoint::of_tile_corner(cell).in_tile_units(cell.zoom()),
            zoom: cell.zoom(),
            world: [
                WorldPoint::of_tile_corner(cell),
                WorldPoint::of_tile_corner(TileId::new(cell.zoom(), column + 1, row)),
                WorldPoint::of_tile_corner(TileId::new(cell.zoom(), column, row + 1)),
            ],
        }
    }

    #[must_use]
    pub fn local(&self, chains: &[Vec<WorldPoint>]) -> Vec<Vec<WorldPoint>> {
        chains
            .iter()
            .map(|chain| {
                chain
                    .iter()
                    .map(|point| point.in_tile_units(self.zoom) - self.corner)
                    .collect()
            })
            .collect()
    }

    #[must_use]
    pub fn world(&self, path: &[WorldPoint]) -> Vec<WorldPoint> {
        let [corner, east, south] = self.world;
        path.iter()
            .map(|point| {
                corner.toward(east, point.along(GridAxis::Across) / Self::SIDE)
                    + (corner.toward(south, point.along(GridAxis::Down) / Self::SIDE) - corner)
            })
            .collect()
    }

    #[must_use]
    pub fn middle() -> WorldPoint {
        WorldPoint::new(Self::HALF, Self::HALF)
    }

    #[must_use]
    pub fn place_of(point: WorldPoint) -> Place {
        let gaps = Self::gaps(point);
        if gaps.iter().any(|gap| *gap < -Self::ON_EDGE) {
            Place::Outside
        } else if gaps.iter().any(|gap| *gap <= Self::ON_EDGE) {
            Place::Edge
        } else {
            Place::Inside
        }
    }

    #[must_use]
    pub fn whole() -> Vec<WorldPoint> {
        Self::CORNERS
            .into_iter()
            .chain(Self::CORNERS.first().copied())
            .collect()
    }

    #[must_use]
    pub fn around(point: WorldPoint) -> f64 {
        let across = point.along(GridAxis::Across);
        let down = point.along(GridAxis::Down);
        let places = [
            across,
            Self::SIDE + down,
            Self::AROUND - Self::SIDE - across,
            Self::AROUND - down,
        ];
        Self::gaps(point)
            .into_iter()
            .zip(places)
            .min_by(|left, right| left.0.abs().total_cmp(&right.0.abs()))
            .map_or(0.0, |nearest| nearest.1)
    }

    #[must_use]
    pub fn clockwise(from: f64, to: f64) -> f64 {
        (to - from).rem_euclid(Self::AROUND)
    }

    #[must_use]
    pub fn corners_between(from: f64, to: f64) -> Vec<WorldPoint> {
        let reach = Self::clockwise(from, to);
        let gone = |corner: &WorldPoint| Self::clockwise(from, Self::around(*corner));
        let mut passed: Vec<WorldPoint> = Self::CORNERS
            .into_iter()
            .filter(|corner| (0.0..reach).contains(&gone(corner)) && gone(corner) > 0.0)
            .collect();
        passed.sort_by(|left, right| gone(left).total_cmp(&gone(right)));
        passed
    }

    fn gaps(point: WorldPoint) -> [f64; 4] {
        let across = point.along(GridAxis::Across);
        let down = point.along(GridAxis::Down);
        [down, Self::SIDE - across, Self::SIDE - down, across]
    }
}
