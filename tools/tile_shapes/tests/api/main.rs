use guide::Trip;
use map_class::Zoom;
use tile_shapes::{Corridor, LonLat, Shore, TileShape, WorldPoint};
use tiles::{GridAxis, TileId};

struct Cell {
    tile: TileId,
}

impl Cell {
    const CLOSE: f64 = 1e-6;

    fn near_matsushima() -> Cell {
        Cell {
            tile: WorldPoint::of_lon_lat(LonLat::new(141.06, 38.37)).cell_at(Zoom::CELL),
        }
    }

    fn at(&self, across: f64, down: f64) -> WorldPoint {
        let column = self.tile.index_along(GridAxis::Across);
        let row = self.tile.index_along(GridAxis::Down);
        let corner = WorldPoint::of_tile_corner(self.tile);
        let east = WorldPoint::of_tile_corner(TileId::new(Zoom::CELL, column + 1, row));
        let south = WorldPoint::of_tile_corner(TileId::new(Zoom::CELL, column, row + 1));
        corner.toward(east, across) + (corner.toward(south, down) - corner)
    }

    fn path(&self, points: &[[f64; 2]]) -> Vec<WorldPoint> {
        points
            .iter()
            .map(|[across, down]| self.at(*across, *down))
            .collect()
    }

    fn share(&self, ring: &[WorldPoint]) -> f64 {
        let whole = self.at(1.0, 1.0) - self.at(0.0, 0.0);
        let doubled: f64 = ring
            .iter()
            .zip(ring.iter().skip(1))
            .map(|(start, finish)| {
                start.along(GridAxis::Across) * finish.along(GridAxis::Down)
                    - finish.along(GridAxis::Across) * start.along(GridAxis::Down)
            })
            .sum();
        (doubled / 2.0).abs() / (whole.along(GridAxis::Across) * whole.along(GridAxis::Down))
    }

    fn sea(&self, lines: &[Vec<WorldPoint>]) -> Option<Vec<Vec<Vec<WorldPoint>>>> {
        match Shore::stitched(lines).sea_in(self.tile) {
            Some(TileShape::Area(polygons)) => Some(polygons),
            Some(TileShape::Spot(_) | TileShape::Line(_)) | None => None,
        }
    }

    fn first_share(&self, lines: &[Vec<WorldPoint>]) -> Option<f64> {
        self.sea(lines)
            .and_then(|polygons| polygons.into_iter().next())
            .and_then(|rings| rings.into_iter().next())
            .map(|ring| self.share(&ring))
    }
}

#[test]
fn a_coast_crossing_a_cell_fills_the_side_on_its_right_and_leaves_the_land() {
    let cell = Cell::near_matsushima();
    let eastward = cell
        .sea(&[cell.path(&[[-0.5, 0.5], [1.5, 0.5]])])
        .expect("sea south of an eastward coast");
    let outer = eastward
        .first()
        .and_then(|rings| rings.first())
        .expect("one sea ring");
    assert_eq!(eastward.len(), 1);
    assert!((cell.share(outer) - 0.5).abs() < Cell::CLOSE);
    assert!(outer.iter().all(|point| point.along(GridAxis::Down)
        >= cell.at(0.0, 0.5).along(GridAxis::Down) - Cell::CLOSE * Cell::CLOSE));
    let westward = cell.first_share(&[cell.path(&[[1.5, 0.25], [-0.5, 0.25]])]);
    assert!(westward.is_some_and(|share| (share - 0.25).abs() < Cell::CLOSE));
}

#[test]
fn a_coast_bending_through_the_cell_takes_in_the_corners_on_its_sea_side() {
    let cell = Cell::near_matsushima();
    let bent = cell.first_share(&[cell.path(&[[0.5, -0.5], [0.5, 0.5], [1.5, 0.5]])]);
    assert!(bent.is_some_and(|share| (share - 0.75).abs() < Cell::CLOSE));
    let back = cell.first_share(&[cell.path(&[[1.5, 0.5], [0.5, 0.5], [0.5, -0.5]])]);
    assert!(back.is_some_and(|share| (share - 0.25).abs() < Cell::CLOSE));
}

#[test]
fn coast_ways_joined_end_to_end_cut_the_cell_as_one_line() {
    let cell = Cell::near_matsushima();
    let joined = cell.first_share(&[
        cell.path(&[[0.5, 0.5], [1.5, 0.5]]),
        cell.path(&[[-0.5, 0.5], [0.5, 0.5]]),
    ]);
    assert!(joined.is_some_and(|share| (share - 0.5).abs() < Cell::CLOSE));
}

#[test]
fn an_island_inside_the_cell_is_a_hole_in_sea_that_fills_the_rest() {
    let cell = Cell::near_matsushima();
    let island = cell.path(&[[0.3, 0.3], [0.3, 0.7], [0.7, 0.7], [0.7, 0.3], [0.3, 0.3]]);
    let sea = cell.sea(&[island]).expect("sea around an island");
    let rings = sea.first().expect("one polygon");
    assert_eq!([sea.len(), rings.len()], [1, 2]);
    assert!((rings.first().map_or(0.0, |ring| cell.share(ring)) - 1.0).abs() < Cell::CLOSE);
    assert!((rings.get(1).map_or(0.0, |ring| cell.share(ring)) - 0.16).abs() < Cell::CLOSE);
}

#[test]
fn a_cell_no_coast_crosses_takes_the_side_of_a_coast_within_a_cell_of_it() {
    let cell = Cell::near_matsushima();
    assert_eq!(cell.sea(&[cell.path(&[[-1.0, 1.4], [2.0, 1.4]])]), None);
    let sea = cell.first_share(&[cell.path(&[[2.0, 1.4], [-1.0, 1.4]])]);
    assert!(sea.is_some_and(|share| (share - 1.0).abs() < Cell::CLOSE));
    assert_eq!(cell.sea(&[cell.path(&[[2.0, 3.0], [-1.0, 3.0]])]), None);
    assert_eq!(cell.sea(&[]), None);
}

#[test]
fn a_coast_that_ends_inside_the_cell_leaves_it_unfilled() {
    let cell = Cell::near_matsushima();
    assert_eq!(cell.sea(&[cell.path(&[[-0.5, 0.5], [0.5, 0.5]])]), None);
}

#[test]
fn a_tile_beyond_the_corridor_is_not_held() {
    let corridor = Corridor::of_trip(
        &include_str!("../../../../data/trips/sample.toml")
            .parse::<Trip>()
            .expect("the sample trip loads"),
    );
    assert!(!corridor.holds(TileId::new(Zoom::MOST, 0, 0)));
    assert!(corridor.outline().to_string().contains("MultiPolygon"));
    assert_ne!(corridor.cells(), Vec::<TileId>::new());
}
