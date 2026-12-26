//! Extracts the files that the game needs from the installer of the free Death Rally for Windows,
//! `DeathRallyWin_10.exe`. NSIS 2 made it: a header, and then each file packed alone with deflate. The files are known
//! by their SHA-256, so the script of the installer with their names is not read, and nothing else of it is kept.

mod inflate;
mod sha256;

use inflate::{Variant, inflate};
use std::fs;
use std::path::Path;

/// The name and the SHA-256 of each file.
pub const FILES: [(&str, &str); 17] = [
    ("ENDANI.haf", "13eef7520ae0a5180484a32a4a31efcbb7438f050c7e96f158cc59fb67e2526f"),
    ("ENDANI0.HAF", "cd20359a766a6ee64137869f65caa91ab6b166dc314ef1ef0561943f7b54a362"),
    ("ENGINE.BPA", "8ff2aff5b4c5d10a1ada9c7529b95bded949d4914f917e6dc6e2fe5448cf14c2"),
    ("IBFILES.BPA", "93f08b317df159aeb229d6ba86bb1c6f40ba9d28fdc10dd81e67639348dc4c74"),
    ("MENU.BPA", "b0993e984066a7e5e7edcfca69476624872a7f322648b0b4961f3c05339f15b1"),
    ("MUSICS.BPA", "9f1e094f2a8763683027614fd97cb8afce5836c158f0d1b25be2842bf334754b"),
    ("SANIM.haf", "4fbb589fe50f8aa7e47ae41245c64578a9112ea843be2089178a08333087c993"),
    ("TR0.BPA", "368fa56187b8e1ca480e7ec1a6f5aad655d259e8b4bc398bc08131eaed4dd45f"),
    ("TR1.BPA", "efa9cd8bec6c240675ef6bfe333638442436c4229cbb9c74772257b8683d4305"),
    ("TR2.BPA", "7f242b788f920e4b00f254f30e49bc98536d7cc58513056b456236a0f4821130"),
    ("TR3.BPA", "d1d7b5db7d6b3529d7c953557c3a76e7570283f9833a306447d9417a95db7b9f"),
    ("TR4.BPA", "238be60f379ea282647ed33157a087b519854cdb821d192878f78f9ef9b0af0d"),
    ("TR5.BPA", "ab0767d3acf7c1f45bdfb3124a4206cfe3cadb650602a399d33a05b521e5a9dd"),
    ("TR6.BPA", "757587f57fe6711b6353a054e654dedcc5b2553d82476c310912e3ac6339e6c2"),
    ("TR7.BPA", "c11dc15b3e8f5e2708d0c6e0cca73ac72ce9d8e88a533e11a3a9c006608805c2"),
    ("TR8.BPA", "c7bfb5142cbc7c95dd42b9c40b298d2e3b3af9bb9d445b6c441369e6dfa24036"),
    ("TR9.BPA", "3c6336f43d7188fc1f1d4d53307ceea43f64342f9262f9a298e28834b5e36912"),
];

/// The files of `known` that are in the installer, all of them or what is wrong, to follow the name of the file.
fn unpack_known(installer: &[u8], known: &[(&'static str, &str)]) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    const SIGNATURE: &[u8] = b"\xEF\xBE\xAD\xDENullsoftInst";
    const HEADER_SIZE: usize = 28; // flags, signature, size of the script, size of it all
    let not_nsis = || "is not the installer of the free Death Rally for Windows, DeathRallyWin_10.exe.".to_string();
    let start = installer.windows(SIGNATURE.len()).position(|bytes| bytes == SIGNATURE).and_then(|at| at.checked_sub(4));
    let start = start.ok_or_else(not_nsis)?;
    let word = |at: usize| installer.get(at..at + 4).map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()));
    let end = (start + word(start + 24).ok_or_else(not_nsis)? as usize).min(installer.len());
    let mut found: Vec<(&'static str, Vec<u8>)> = Vec::new();
    let mut position = start + HEADER_SIZE;
    let mut is_script = true; // the first block
    while let Some(word) = word(position).filter(|_| position + 4 <= end) {
        let (is_packed, size) = (word >> 31 == 1, (word & 0x7FFF_FFFF) as usize);
        let Some(block) = installer.get(position + 4..position + 4 + size) else { break };
        position += 4 + size;
        if std::mem::take(&mut is_script) {
            continue;
        }
        let file = if is_packed { inflate(block, Variant::Nsis) } else { Some(block.to_vec()) };
        let Some(file) = file else { continue };
        let sum = sha256::sha256(&file);
        if let Some((name, _)) = known.iter().find(|(name, other)| *other == sum && found.iter().all(|(had, _)| had != name)) {
            found.push((name, file));
        }
    }
    let missing: Vec<&str> =
        known.iter().map(|(name, _)| *name).filter(|name| found.iter().all(|(had, _)| had != name)).collect();
    if !missing.is_empty() {
        let missing = missing.join(", ");
        return Err(format!("lacks {missing}. It has to be the installer of Death Rally 1.0 for Windows, DeathRallyWin_10.exe."));
    }
    Ok(found)
}

pub fn unpack(installer: &[u8]) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    unpack_known(installer, &FILES)
}

/// Writes the files into `folder`, which is created if needed, and returns their names. Saved games and the
/// settings stay as they are.
pub fn install(installer: &Path, folder: &Path) -> Result<Vec<&'static str>, String> {
    fn error(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
        move |error| format!("{}: {error}", path.display())
    }
    let name = installer.file_name().unwrap_or_default().to_string_lossy();
    let files = unpack(&fs::read(installer).map_err(error(installer))?).map_err(|problem| format!("{name} {problem}"))?;
    fs::create_dir_all(folder).map_err(error(folder))?;
    for (name, file) in &files {
        let (path, part) = (folder.join(name), folder.join(format!("{name}.part")));
        fs::write(&part, file).map_err(error(&part))?;
        fs::rename(&part, &path).map_err(error(&path))?;
    }
    Ok(files.into_iter().map(|(name, _)| name).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored block of NSIS: its length, and no copy of it with all bits turned around.
    fn packed(file: &[u8]) -> Vec<u8> {
        let mut block = vec![1];
        block.extend_from_slice(&(file.len() as u16).to_le_bytes());
        block.extend_from_slice(file);
        block
    }

    fn installer(blocks: &[(bool, Vec<u8>)]) -> Vec<u8> {
        let mut data = Vec::new();
        for (is_packed, block) in blocks {
            data.extend_from_slice(&(block.len() as u32 | (*is_packed as u32) << 31).to_le_bytes());
            data.extend_from_slice(block);
        }
        let mut installer = b"MZ the program that unpacks".to_vec();
        installer.extend_from_slice(&0u32.to_le_bytes());
        installer.extend_from_slice(b"\xEF\xBE\xAD\xDENullsoftInst");
        installer.extend_from_slice(&0u32.to_le_bytes());
        installer.extend_from_slice(&(28 + data.len() as u32).to_le_bytes());
        installer.extend_from_slice(&data);
        installer
    }

    #[test]
    fn known_files_are_found_by_their_sum() {
        let known = [("B.TXT", sha256::sha256(b"bee")), ("A.TXT", sha256::sha256(b"a"))];
        let known: Vec<(&str, &str)> = known.iter().map(|(name, sum)| (*name, sum.as_str())).collect();
        let blocks = [(true, packed(b"script")), (true, packed(b"a")), (false, b"other".to_vec()), (false, b"bee".to_vec())];
        let files = unpack_known(&installer(&blocks), &known).unwrap();
        assert_eq!(files, vec![("A.TXT", b"a".to_vec()), ("B.TXT", b"bee".to_vec())]);
    }

    #[test]
    fn missing_files_are_named() {
        let known = [("A.TXT", sha256::sha256(b"a")), ("B.TXT", sha256::sha256(b"bee"))];
        let known: Vec<(&str, &str)> = known.iter().map(|(name, sum)| (*name, sum.as_str())).collect();
        let error = unpack_known(&installer(&[(true, packed(b"script")), (true, packed(b"a"))]), &known).unwrap_err();
        assert!(error.contains("lacks B.TXT."), "{error}");
        assert!(unpack_known(b"MZ nothing", &known).unwrap_err().starts_with("is not the installer"));
    }
}
