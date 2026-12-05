use tiles::TileId;

mod cell_square;
mod cut;
mod nearest;
mod run;
mod stitching;

use crate::WorldPoint;
use cell_square::CellSquare;
use cut::{Cut, RingKind};
use nearest::Nearest;
use run::{Run, RunRings};
use stitching::Stitching;

use super::TileShape;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shore {
    chains: Vec<Vec<WorldPoint>>,
}

impl Shore {
    #[must_use]
    pub fn stitched(lines: &[Vec<WorldPoint>]) -> Shore {
        Shore {
            chains: Stitching::chains_of(lines),
        }
    }

    #[must_use]
    pub fn sea_in(&self, cell: TileId) -> Option<TileShape> {
        let square = CellSquare::of_cell(cell);
        let local = square.local(&self.chains);
        let cuts: Vec<Cut> = local.iter().map(|chain| Cut::of_chain(chain)).collect();
        let polygons: Vec<Vec<Vec<WorldPoint>>> = Self::outers(&local, &cuts)
            .iter()
            .map(|outer| Self::polygon_around(outer, &cuts, square))
            .collect();
        (!polygons.is_empty() && !cuts.contains(&Cut::Dangling))
            .then_some(TileShape::Area(polygons))
    }

    fn outers(local: &[Vec<WorldPoint>], cuts: &[Cut]) -> Vec<Vec<WorldPoint>> {
        let runs: Vec<Run> = cuts
            .iter()
            .flat_map(Cut::runs)
            .filter_map(|path| Run::of_path(path))
            .collect();
        RunRings::traced(&runs)
            .into_iter()
            .chain(
                runs.is_empty()
                    .then(|| Self::open_sea(local, cuts))
                    .flatten(),
            )
            .chain(
                cuts.iter()
                    .filter_map(|cut| cut.ring(RingKind::Water))
                    .map(<[WorldPoint]>::to_vec),
            )
            .collect()
    }

    fn open_sea(local: &[Vec<WorldPoint>], cuts: &[Cut]) -> Option<Vec<WorldPoint>> {
        if cuts.iter().any(|cut| cut.ring(RingKind::Island).is_some()) {
            Some(CellSquare::whole())
        } else if cuts.iter().any(|cut| cut.ring(RingKind::Water).is_some()) {
            None
        } else {
            Nearest::sea_at(CellSquare::middle(), local).then(CellSquare::whole)
        }
    }

    fn polygon_around(
        outer: &[WorldPoint],
        cuts: &[Cut],
        square: CellSquare,
    ) -> Vec<Vec<WorldPoint>> {
        std::iter::once(outer)
            .chain(
                cuts.iter()
                    .filter_map(|cut| cut.ring(RingKind::Island))
                    .filter(|island| island.first().is_some_and(|point| point.enclosed_by(outer))),
            )
            .map(|ring| square.world(ring))
            .collect()
    }
}
