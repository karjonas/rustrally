//! The archives .BPA of the original game: how many files there are (4 bytes), 255 entries with a
//! scrambled name (13 bytes) and a size, and then the files.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const ENTRIES: usize = 255;
const NAME_SIZE: usize = 13; // with a zero at the end
const ENTRY_SIZE: usize = NAME_SIZE + 4;

/// The path of a file whose name may have other capitals: the game asks for endani.haf and
/// ENDANI.HAF. Those of the folders do matter.
pub fn find_file(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    let (Some(name), false) = (path.file_name(), path.exists()) else { return path.into() };
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let entries = folder.read_dir().into_iter().flatten().flatten();
    let found = entries.map(|entry| entry.file_name()).find(|entry| entry.eq_ignore_ascii_case(name));
    found.map_or(path.into(), |found| path.with_file_name(found))
}

fn scrambled(name: &str) -> Vec<u8> {
    name.bytes().zip((0..=39).rev()).map(|(letter, place)| letter.to_ascii_uppercase().wrapping_add(3 * place)).collect()
}

fn readable(scrambled: &[u8]) -> String {
    let letters = scrambled.iter().zip((0..=39).rev()).take_while(|(letter, _)| **letter != 0);
    letters.map(|(letter, place)| char::from(letter.wrapping_sub(3 * place))).collect()
}

pub fn read_file(archive: &Path, file: &str) -> io::Result<Vec<u8>> {
    read_from(File::open(find_file(archive))?, file)
}

/// All files with their names.
pub fn read_all(mut archive: impl Read) -> io::Result<Vec<(String, Vec<u8>)>> {
    let (count, entries) = read_entries(&mut archive)?;
    let mut read = |entry: &[u8; ENTRY_SIZE]| {
        let (name, size) = entry.split_last_chunk().unwrap();
        let size = u32::from_le_bytes(*size) as u64;
        let mut bytes = Vec::new();
        if archive.by_ref().take(size).read_to_end(&mut bytes)? as u64 != size {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok((readable(name), bytes))
    };
    entries.as_chunks().0.iter().take(count).map(&mut read).collect()
}

fn read_entries(archive: &mut impl Read) -> io::Result<(usize, [u8; ENTRIES * ENTRY_SIZE])> {
    let mut count = [0; 4];
    let mut entries = [0; ENTRIES * ENTRY_SIZE];
    archive.read_exact(&mut count)?;
    archive.read_exact(&mut entries)?;
    Ok((u32::from_le_bytes(count) as usize, entries))
}

fn read_from(mut archive: impl Read + Seek, file: &str) -> io::Result<Vec<u8>> {
    let (count, entries) = read_entries(&mut archive)?;
    let wanted = scrambled(file);
    let mut offset = 0;
    for entry in entries.as_chunks::<ENTRY_SIZE>().0.iter().take(count) {
        let (name, size) = entry.split_last_chunk().unwrap();
        let size = u32::from_le_bytes(*size);
        if name.split(|letter| *letter == 0).next() == Some(&wanted) {
            archive.seek(SeekFrom::Current(offset))?;
            let mut bytes = vec![0; size as usize];
            archive.read_exact(&mut bytes)?;
            return Ok(bytes);
        }
        offset += size as i64;
    }
    Err(io::ErrorKind::NotFound.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_found_by_their_scrambled_name() {
        let mut archive = vec![2, 0, 0, 0];
        for (name, size) in [("FIRST.BPK", 3_u32), ("A.PAL", 2)] {
            let mut name = scrambled(name);
            name.resize(NAME_SIZE, 0);
            archive.extend(name);
            archive.extend(size.to_le_bytes());
        }
        archive.resize(4 + ENTRIES * ENTRY_SIZE, 0);
        archive.extend([1, 2, 3, 4, 5]);
        let read = |file| read_from(io::Cursor::new(&archive), file).ok();
        assert_eq!(read("first.bpk"), Some(vec![1, 2, 3]));
        assert_eq!(read("A.PAL"), Some(vec![4, 5]));
        assert_eq!(read("A.PA"), None);
        let all = read_all(&archive[..]).unwrap();
        assert_eq!(all, [("FIRST.BPK".into(), vec![1, 2, 3]), ("A.PAL".into(), vec![4, 5])]);
        assert!(read_all(&archive[..archive.len() - 1]).is_err());
    }
}
