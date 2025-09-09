use std::path::Path;
use std::io::{BufReader, Read, Write};
use std::fs::File;

pub struct Chunk {
    pub id: u64,
    pub data: Vec<u8>
}
pub fn split(path: &Path, chunk_size: usize) -> Vec<Chunk> {
  let file = File::open(path).unwrap();
  let mut reader = BufReader::new(file);

  let mut chunks = Vec::new();
  let mut buffer = vec![0u8;chunk_size];
  let mut id = 0;

  loop {
      let n = reader.read(&mut buffer).unwrap();
      if n == 0 {
          break;
      }
      let data = buffer[..n].to_vec();
      chunks.push(Chunk{
        id,
        data
      });
      id = id+1;
  }

  chunks
}  

pub fn reassemble(chunks: &[Chunk], output: &Path) {
    let mut file = File::create(output).unwrap();
    for chunk in chunks {
        file.write_all(&chunk.data).unwrap();
    }
}
