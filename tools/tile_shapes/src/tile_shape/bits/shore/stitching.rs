use std::collections::{BTreeMap, BTreeSet};

use tiles::GridAxis;

use crate::WorldPoint;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stitching {
    chains: Vec<Vec<WorldPoint>>,
    seen: BTreeSet<usize>,
}

impl Stitching {
    #[must_use]
    pub fn chains_of(lines: &[Vec<WorldPoint>]) -> Vec<Vec<WorldPoint>> {
        let starts: BTreeMap<[u64; 2], usize> = lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| Some((Self::key(line.first()?), index)))
            .collect();
        let next: Vec<Option<usize>> = lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                line.last()
                    .and_then(|last| starts.get(&Self::key(last)).copied())
                    .filter(|found| *found != index)
            })
            .collect();
        let led: BTreeSet<usize> = next.iter().flatten().copied().collect();
        (0..lines.len())
            .filter(|index| !led.contains(index))
            .chain(0..lines.len())
            .fold(Stitching::default(), |stitching, first| {
                if stitching.seen.contains(&first) {
                    stitching
                } else {
                    let members = stitching.members_from(&next, first);
                    stitching.with_chain(lines, members)
                }
            })
            .chains
    }

    fn key(point: &WorldPoint) -> [u64; 2] {
        [
            point.along(GridAxis::Across).to_bits(),
            point.along(GridAxis::Down).to_bits(),
        ]
    }

    fn members_from(&self, next: &[Option<usize>], first: usize) -> Vec<usize> {
        std::iter::successors(Some(first), |at| {
            next.get(*at)
                .copied()
                .flatten()
                .filter(|following| *following != first)
        })
        .take(next.len())
        .take_while(|member| !self.seen.contains(member))
        .collect()
    }

    fn with_chain(mut self, lines: &[Vec<WorldPoint>], members: Vec<usize>) -> Stitching {
        let points = members.iter().enumerate().flat_map(|(place, member)| {
            lines
                .get(*member)
                .into_iter()
                .flatten()
                .skip(usize::from(place > 0))
                .copied()
        });
        self.chains.push(points.collect());
        self.seen.extend(members);
        self
    }
}
