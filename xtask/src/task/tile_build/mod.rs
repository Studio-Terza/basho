mod tile_arguments;
mod tile_source;

use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use guide::Trip;
use osm_items::OsmLine;
use tile_draft::{Pyramid, TileItem};
use tile_shapes::{Corridor, Shore, WorldPoint};

use crate::task::failure::Failure;
use crate::task::flag::Flag;
use crate::task::trip_text::TripText;
use crate::task::workspace::Workspace;
use basho_lints::Site;
pub use tile_arguments::TileArguments;
use tile_source::TileSource;

pub struct TileBuild;

impl TileBuild {
    const ARCHIVE: &str = "crates/app/assets/basho.tiles";

    pub fn write_archive(
        workspace: &Workspace,
        flags: impl Iterator<Item = Flag>,
    ) -> Result<(), Failure> {
        let arguments = TileArguments::from_flags(flags)?;
        let path = arguments
            .trip()
            .map_or_else(|| TripText::path_in(workspace), Path::to_path_buf);
        let text = fs::read_to_string(&path).map_err(|error| Failure::Io {
            site: Site::from(path.as_path()),
            error,
        })?;
        let corridor = Corridor::of_trip(&text.parse::<Trip>()?);
        let features = TileSource::locate(workspace, arguments.regions()).features(&corridor)?;
        let cells = corridor.cells();
        let mut pyramid = Pyramid::new(corridor);
        let shore = Shore::stitched(&Self::taken_into(&features, &mut pyramid)?);
        cells
            .iter()
            .filter_map(|cell| shore.sea_in(*cell))
            .for_each(|sea| pyramid.take(&TileItem::sea(sea)));
        let archive: PathBuf = workspace.root().join(Self::ARCHIVE);
        let failed = |error| Failure::Io {
            site: Site::from(archive.as_path()),
            error,
        };
        let written = pyramid.archive().map_err(failed)?;
        fs::write(&archive, written.bytes()).map_err(failed)
    }

    pub fn taken_into(
        features: &Path,
        pyramid: &mut Pyramid,
    ) -> Result<Vec<Vec<WorldPoint>>, Failure> {
        let failed = |error| Failure::Io {
            site: Site::from(features),
            error,
        };
        BufReader::new(File::open(features).map_err(failed)?)
            .lines()
            .try_fold(Vec::new(), |mut coasts, line| {
                let parsed: OsmLine = line.map_err(failed)?.parse().map_err(Failure::MapData)?;
                parsed.tile_item().iter().for_each(|item| {
                    coasts.extend(item.coast().map(<[WorldPoint]>::to_vec));
                    pyramid.take(item);
                });
                Ok(coasts)
            })
    }
}
