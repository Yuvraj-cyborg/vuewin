use vuewin::chunk::{split, reassemble};
use std::path::Path;
fn main() {
    let chunks = split(Path::new("assets/sample.mp4"), 1024*1024);
    reassemble(&chunks, Path::new("assets/output.mp4"));
}
