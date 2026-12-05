use std::path::{Path, PathBuf};

use guide::Trip;
use tile_draft::Pyramid;
use tile_shapes::Corridor;
use xtask::Command;
use xtask::task::flag::Flag;
use xtask::task::tile_build::{TileArguments, TileBuild};
use xtask::task::workspace::Workspace;

const FEATURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/api/task/tile_build/features.geojsonseq"
);

struct Words;

impl Words {
    fn flags(words: &[&str]) -> impl Iterator<Item = Flag> {
        words
            .iter()
            .map(|word| Flag::new((*word).to_owned()))
            .collect::<Vec<Flag>>()
            .into_iter()
    }
}

#[test]
fn a_trip_file_among_the_map_files_names_the_trip() {
    let named = TileArguments::from_flags(Words::flags(&["a.osm.pbf", "trip.toml", "b.osm.pbf"]))
        .expect("map files are given");
    assert_eq!(named.trip(), Some(Path::new("trip.toml")));
    assert_eq!(
        named.regions(),
        [PathBuf::from("a.osm.pbf"), PathBuf::from("b.osm.pbf")]
    );
    let built_in =
        TileArguments::from_flags(Words::flags(&["a.osm.pbf"])).expect("a map file is given");
    assert_eq!(built_in.trip(), None);
}

#[test]
fn a_tile_build_with_no_map_file_fails_before_reading_anything() {
    assert!(TileArguments::from_flags(Words::flags(&["trip.toml"])).is_err());
    assert!(TileBuild::write_archive(&Workspace::locate(), Words::flags(&["trip.toml"])).is_err());
    let command: Command = "tile-build".parse().expect("tile-build is a command");
    assert!(command.run(Words::flags(&["trip.toml"])).is_err());
}

#[test]
fn reading_the_features_hands_back_each_coastline_it_draws() {
    let trip: Trip = include_str!("../../../../../data/trips/sample.toml")
        .parse()
        .expect("the sample trip loads");
    let mut pyramid = Pyramid::new(Corridor::of_trip(&trip));
    let coasts =
        TileBuild::taken_into(Path::new(FEATURES), &mut pyramid).expect("the features read");
    assert_eq!(coasts.iter().map(Vec::len).collect::<Vec<usize>>(), [2]);
}
