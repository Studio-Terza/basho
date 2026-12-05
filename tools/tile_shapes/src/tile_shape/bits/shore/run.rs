use std::collections::BTreeSet;

use crate::WorldPoint;

use super::cell_square::CellSquare;

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    path: Vec<WorldPoint>,
    entry: f64,
    exit: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunRings {
    rings: Vec<Vec<WorldPoint>>,
    used: BTreeSet<usize>,
}

impl Run {
    #[must_use]
    pub fn of_path(path: &[WorldPoint]) -> Option<Run> {
        Some(Run {
            entry: CellSquare::around(*path.first()?),
            exit: CellSquare::around(*path.last()?),
            path: path.to_vec(),
        })
    }

    #[must_use]
    pub fn leg_among(&self, runs: &[Run]) -> Vec<WorldPoint> {
        self.following(runs)
            .and_then(|next| runs.get(next))
            .into_iter()
            .flat_map(|next| {
                self.path
                    .iter()
                    .copied()
                    .chain(CellSquare::corners_between(self.exit, next.entry))
            })
            .collect()
    }

    #[must_use]
    pub fn following(&self, runs: &[Run]) -> Option<usize> {
        runs.iter()
            .enumerate()
            .min_by(|left, right| {
                CellSquare::clockwise(self.exit, left.1.entry)
                    .total_cmp(&CellSquare::clockwise(self.exit, right.1.entry))
            })
            .map(|nearest| nearest.0)
    }
}

impl RunRings {
    #[must_use]
    pub fn traced(runs: &[Run]) -> Vec<Vec<WorldPoint>> {
        (0..runs.len())
            .fold(RunRings::default(), |traced, first| {
                if traced.used.contains(&first) {
                    traced
                } else {
                    let order = traced.order_from(runs, first);
                    traced.with_ring(runs, order)
                }
            })
            .rings
    }

    fn order_from(&self, runs: &[Run], first: usize) -> Vec<usize> {
        std::iter::successors(Some(first), |at| {
            runs.get(*at)
                .and_then(|run| run.following(runs))
                .filter(|next| *next != first && !self.used.contains(next))
        })
        .take(runs.len())
        .collect()
    }

    fn with_ring(mut self, runs: &[Run], order: Vec<usize>) -> RunRings {
        let ring: Vec<WorldPoint> = order
            .iter()
            .filter_map(|at| runs.get(*at))
            .flat_map(|run| run.leg_among(runs))
            .collect();
        self.rings
            .push(ring.iter().copied().chain(ring.first().copied()).collect());
        self.used.extend(order);
        self
    }
}
