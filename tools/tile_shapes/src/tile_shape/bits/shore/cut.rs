use std::cmp::Ordering;

use crate::WorldPoint;

use super::super::line_runs::{LineRuns, Margin};
use super::cell_square::{CellSquare, Place};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    Meet,
    Apart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingKind {
    Water,
    Island,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    Crossing(Vec<Vec<WorldPoint>>),
    Ring(RingKind, Vec<WorldPoint>),
    Dangling,
    Outside,
}

impl Cut {
    const LEAST_RING: usize = 4;

    #[must_use]
    pub fn of_chain(chain: &[WorldPoint]) -> Cut {
        let outside = chain
            .iter()
            .position(|point| CellSquare::place_of(*point) == Place::Outside);
        match (Self::ends_of(chain), outside) {
            (Ends::Meet, None) => Cut::Ring(Self::kind_of(chain), chain.to_vec()),
            (Ends::Meet, Some(at)) => {
                let turned: Vec<WorldPoint> = chain
                    .iter()
                    .skip(at)
                    .chain(chain.iter().skip(1).take(at))
                    .copied()
                    .collect();
                Self::crossing(LineRuns::within(&turned, Margin::Exact))
            }
            (Ends::Apart, _) => {
                if [chain.first(), chain.last()]
                    .into_iter()
                    .flatten()
                    .any(|end| CellSquare::place_of(*end) == Place::Inside)
                {
                    Cut::Dangling
                } else {
                    Self::crossing(LineRuns::within(chain, Margin::Exact))
                }
            }
        }
    }

    #[must_use]
    pub fn runs(&self) -> &[Vec<WorldPoint>] {
        match self {
            Cut::Crossing(runs) => runs,
            Cut::Ring(..) | Cut::Dangling | Cut::Outside => &[],
        }
    }

    #[must_use]
    pub fn ring(&self, wanted: RingKind) -> Option<&[WorldPoint]> {
        match self {
            Cut::Ring(kind, ring) if *kind == wanted => Some(ring),
            Cut::Ring(..) | Cut::Crossing(_) | Cut::Dangling | Cut::Outside => None,
        }
    }

    fn ends_of(chain: &[WorldPoint]) -> Ends {
        if chain.len() >= Self::LEAST_RING && chain.first() == chain.last() {
            Ends::Meet
        } else {
            Ends::Apart
        }
    }

    fn kind_of(ring: &[WorldPoint]) -> RingKind {
        let doubled: f64 = ring
            .iter()
            .zip(ring.iter().skip(1))
            .map(|(start, finish)| start.cross(*finish))
            .sum();
        match doubled.partial_cmp(&0.0) {
            Some(Ordering::Greater) => RingKind::Water,
            _ => RingKind::Island,
        }
    }

    fn crossing(runs: Vec<Vec<WorldPoint>>) -> Cut {
        if runs.is_empty() {
            Cut::Outside
        } else {
            Cut::Crossing(runs)
        }
    }
}
