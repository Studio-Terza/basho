use guide::Trip;
use map_class::Zoom;
use tile_shapes::{Corridor, GridPoint, LonLat, PathKind, Shore, TileShape, WorldPoint};
use tiles::{GridAxis, TileId};

struct Cell {
    tile: TileId,
}

impl Cell {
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

    fn fraction(&self, point: WorldPoint, axis: GridAxis) -> f64 {
        let whole = self.at(1.0, 1.0) - self.at(0.0, 0.0);
        (point - self.at(0.0, 0.0)).along(axis) / whole.along(axis)
    }

    fn share(&self, ring: &[WorldPoint]) -> String {
        let doubled: f64 = ring
            .iter()
            .zip(ring.iter().skip(1))
            .map(|(start, finish)| {
                self.fraction(*start, GridAxis::Across) * self.fraction(*finish, GridAxis::Down)
                    - self.fraction(*finish, GridAxis::Across)
                        * self.fraction(*start, GridAxis::Down)
            })
            .sum();
        format!("{:.4}", (doubled / 2.0).abs())
    }

    fn polygons(&self, lines: &[Vec<WorldPoint>]) -> Vec<Vec<Vec<WorldPoint>>> {
        match Shore::stitched(lines).sea_in(self.tile) {
            Some(TileShape::Area(polygons)) => polygons,
            Some(TileShape::Spot(_) | TileShape::Line(_)) | None => Vec::new(),
        }
    }

    fn shares(&self, lines: &[Vec<WorldPoint>]) -> Vec<Vec<String>> {
        self.polygons(lines)
            .iter()
            .map(|rings| rings.iter().map(|ring| self.share(ring)).collect())
            .collect()
    }

    fn extent(&self, lines: &[Vec<WorldPoint>]) -> String {
        let points: Vec<WorldPoint> = self
            .polygons(lines)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let along = |axis| points.iter().map(move |point| self.fraction(*point, axis));
        format!(
            "{:.4} {:.4} {:.4} {:.4}",
            along(GridAxis::Across).fold(f64::INFINITY, f64::min),
            along(GridAxis::Across).fold(f64::NEG_INFINITY, f64::max),
            along(GridAxis::Down).fold(f64::INFINITY, f64::min),
            along(GridAxis::Down).fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

#[test]
fn a_coast_crossing_a_cell_fills_the_side_on_its_right() {
    let cell = Cell::near_matsushima();
    let eastward = [cell.path(&[[-0.5, 0.5], [1.5, 0.5]])];
    assert_eq!(cell.shares(&eastward), [["0.5000"]]);
    assert_eq!(cell.extent(&eastward), "0.0000 1.0000 0.5000 1.0000");
    let westward = [cell.path(&[[1.5, 0.25], [-0.5, 0.25]])];
    assert_eq!(cell.shares(&westward), [["0.2500"]]);
    assert_eq!(cell.extent(&westward), "0.0000 1.0000 0.0000 0.2500");
    let southward = [cell.path(&[[0.5, -0.5], [0.5, 1.5]])];
    assert_eq!(cell.shares(&southward), [["0.5000"]]);
    assert_eq!(cell.extent(&southward), "0.0000 0.5000 0.0000 1.0000");
}

#[test]
fn a_coast_bending_through_the_cell_takes_in_the_corners_on_its_sea_side() {
    let cell = Cell::near_matsushima();
    let bent = [cell.path(&[[0.5, -0.5], [0.5, 0.5], [1.5, 0.5]])];
    assert_eq!(cell.shares(&bent), [["0.7500"]]);
    let back = [cell.path(&[[1.5, 0.5], [0.5, 0.5], [0.5, -0.5]])];
    assert_eq!(cell.shares(&back), [["0.2500"]]);
    let island_level_with_the_bend =
        cell.path(&[[0.25, 0.5], [0.23, 0.5], [0.24, 0.55], [0.25, 0.5]]);
    assert_eq!(
        cell.shares(&[bent[0].clone(), island_level_with_the_bend]),
        [["0.7500", "0.0005"]]
    );
}

#[test]
fn coasts_facing_each_other_close_one_sea_and_a_third_closes_its_own() {
    let cell = Cell::near_matsushima();
    let coasts = [
        cell.path(&[[-0.5, 0.3], [1.5, 0.3]]),
        cell.path(&[[1.5, 0.7], [-0.5, 0.7]]),
        cell.path(&[[1.5, 0.1], [-0.5, 0.1]]),
    ];
    assert_eq!(cell.shares(&coasts), [["0.4000"], ["0.1000"]]);
}

#[test]
fn a_coast_that_ends_on_the_cell_edge_is_cut_there() {
    let cell = Cell::near_matsushima();
    let coast = [cell.path(&[[-0.5, 0.3], [0.5, 0.5], [0.0, 0.75]])];
    assert_eq!(cell.shares(&coast), [["0.0875"]]);
}

#[test]
fn a_coast_that_ends_inside_the_cell_leaves_it_unfilled() {
    let cell = Cell::near_matsushima();
    let none = Vec::<Vec<String>>::new();
    assert_eq!(cell.shares(&[cell.path(&[[1.5, 0.6], [0.5, 0.6]])]), none);
    let winding_in = cell.path(&[[-0.5, 0.2], [0.2, 0.3], [0.4, 0.2], [0.6, 0.3]]);
    assert_eq!(cell.shares(&[winding_in]), none);
    let wholly_in = cell.path(&[[0.2, 0.2], [0.4, 0.3], [0.6, 0.3], [0.8, 0.2]]);
    assert_eq!(cell.shares(&[wholly_in]), none);
}

#[test]
fn an_island_inside_the_cell_is_a_hole_in_sea_that_fills_the_rest() {
    let cell = Cell::near_matsushima();
    let island = cell.path(&[[0.3, 0.3], [0.3, 0.7], [0.7, 0.7], [0.7, 0.3], [0.3, 0.3]]);
    assert_eq!(cell.shares(&[island]), [["1.0000", "0.1600"]]);
    let touching = cell.path(&[[0.5, 0.0], [0.4, 0.1], [0.5, 0.2], [0.6, 0.1], [0.5, 0.0]]);
    assert_eq!(cell.shares(&[touching]), [["1.0000", "0.0200"]]);
}

#[test]
fn a_coast_ring_wound_around_water_is_a_sea_of_its_own() {
    let cell = Cell::near_matsushima();
    let lagoon = cell.path(&[[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7], [0.3, 0.3]]);
    assert_eq!(cell.shares(&[lagoon]), [["0.1600"]]);
}

#[test]
fn each_island_is_a_hole_only_in_the_sea_that_holds_it() {
    let cell = Cell::near_matsushima();
    let west = cell.path(&[[0.1, -0.5], [0.3, 1.5]]);
    let west_island = cell.path(&[[0.18, 0.5], [0.16, 0.5], [0.17, 0.55], [0.18, 0.5]]);
    let east_island = cell.path(&[[0.81, 0.6], [0.82, 0.65], [0.83, 0.6], [0.81, 0.6]]);
    let leaning_out = cell.path(&[[0.85, 1.5], [0.75, -0.5]]);
    let leaning_in = cell.path(&[[0.75, 1.5], [0.85, -0.5]]);
    let expected = [["0.2000", "0.0005"], ["0.2000", "0.0005"]];
    assert_eq!(
        cell.shares(&[
            west.clone(),
            leaning_out,
            west_island.clone(),
            east_island.clone()
        ]),
        expected
    );
    assert_eq!(
        cell.shares(&[west, leaning_in, west_island, east_island]),
        expected
    );
}

#[test]
fn coast_ways_joined_end_to_end_act_as_one_line() {
    let cell = Cell::near_matsushima();
    let joined = [
        cell.path(&[[0.5, 0.5], [1.5, 0.5]]),
        cell.path(&[[-0.5, 0.5], [0.5, 0.5]]),
    ];
    assert_eq!(cell.shares(&joined), [["0.5000"]]);
    let spike = [
        cell.path(&[[0.2, 1.3], [-1.0, 1.3]]),
        cell.path(&[[-1.0, 1.8], [0.2, 1.3]]),
    ];
    assert_eq!(cell.shares(&spike), [["1.0000"]]);
}

#[test]
fn a_cell_no_coast_crosses_takes_the_side_of_a_coast_within_a_cell_of_it() {
    let cell = Cell::near_matsushima();
    let whole = [["1.0000"]];
    let none = Vec::<Vec<String>>::new();
    assert_eq!(cell.shares(&[cell.path(&[[2.0, 1.5], [-1.0, 1.5]])]), whole);
    assert_eq!(cell.shares(&[cell.path(&[[-1.0, 1.5], [2.0, 1.5]])]), none);
    assert_eq!(cell.shares(&[cell.path(&[[2.0, 3.0], [-1.0, 3.0]])]), none);
    assert_eq!(cell.shares(&[cell.path(&[[1.4, -2.0], [1.4, 3.0]])]), whole);
    assert_eq!(cell.shares(&[cell.path(&[[0.5, 1.2], [0.5, 3.0]])]), none);
    assert_eq!(cell.shares(&[]), none);
}

#[test]
fn the_nearest_of_two_coasts_decides() {
    let cell = Cell::near_matsushima();
    let near = cell.path(&[[2.0, 1.4], [-1.0, 1.4]]);
    let far = cell.path(&[[1.45, 3.0], [1.45, -2.0]]);
    assert_eq!(cell.shares(&[near, far]), [["1.0000"]]);
}

#[test]
fn at_a_sharp_corner_the_coast_decides_by_how_it_turns() {
    let cell = Cell::near_matsushima();
    let spike = [cell.path(&[[-1.0, 1.3], [0.2, 1.3], [-1.0, 1.8]])];
    assert_eq!(cell.shares(&spike), Vec::<Vec<String>>::new());
    let back = [cell.path(&[[-1.0, 1.8], [0.2, 1.3], [-1.0, 1.3]])];
    assert_eq!(cell.shares(&back), [["1.0000"]]);
}

#[test]
fn a_line_is_kept_a_buffer_beyond_its_tile_and_on_the_buffer_edge() {
    let tile = WorldPoint::of_lon_lat(LonLat::new(141.06, 38.37)).cell_at(Zoom::MOST);
    let column = tile.index_along(GridAxis::Across);
    let row = tile.index_along(GridAxis::Down);
    let corner =
        |across: u32, down: u32| WorldPoint::of_tile_corner(TileId::new(Zoom::MOST, across, down));
    let origin = corner(column, row).in_tile_units(Zoom::MOST);
    let local = |point: WorldPoint| point.in_tile_units(Zoom::MOST) - origin;
    let cut = |line: Vec<WorldPoint>| {
        let ends = [line[0], line[1]].map(local);
        let expected = GridPoint::path_from(&[
            ends[0].toward(ends[1], 21.0 / 64.0),
            ends[0].toward(ends[1], 43.0 / 64.0),
        ]);
        let kept = TileShape::Line(line)
            .drawn_at(Zoom::MOST)
            .and_then(|drawn| drawn.cut_in(tile))
            .expect("the line crosses the tile");
        assert_eq!(kept.kind(), PathKind::Line);
        assert_eq!(kept.paths(), [expected]);
    };
    cut(vec![
        corner(column - 1, row).toward(corner(column - 1, row + 1), 0.5),
        corner(column + 2, row).toward(corner(column + 2, row + 1), 0.5),
    ]);
    cut(vec![
        corner(column - 1, row - 1).toward(corner(column - 1, row), 63.0 / 64.0),
        corner(column + 2, row - 1).toward(corner(column + 2, row), 63.0 / 64.0),
    ]);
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
