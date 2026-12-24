//! Campaign saves. One folder per campaign under `saves/`; phase 0 writes only the metadata.
//! The engine's save container (snapshot plus command log) will live in the same folder.

use std::path::{Path, PathBuf};

use laplace_schelling::calendar::Date;
use serde::{Deserialize, Serialize};

pub const FORMAT: u32 = 1;
/// The game's version and the commit it was built from, written in every save.
pub const GAME_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "+", env!("BF_COMMIT"));
const META: &str = "campaign.ron";
/// The engine save (snapshot and command history), next to the campaign file.
pub const WORLD_FILE: &str = "world.lss";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveMeta {
    pub format: u32,
    pub name: String,
    pub scenario: String,
    pub seed: u64,
    /// Tag of the player's country; `None` until it is chosen on the map.
    pub player: Option<String>,
    pub date: Date,
    /// Seconds since the Unix epoch.
    pub created: u64,
    pub last_played: u64,
    /// Journal entries the player pinned to the side panel, by entry id. The interface's own
    /// state: the simulation never reads it.
    #[serde(default)]
    pub pinned: Vec<String>,
    /// H8: the starting rule "historical pressure" as chosen when the campaign was created, for
    /// good; `None` in the campaigns of before the choice, which take it from the game's files.
    #[serde(default)]
    pub historical_pressure: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Save {
    pub dir: PathBuf,
    pub meta: SaveMeta,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Folder name from the campaign name: lower-case ASCII letters, digits and dashes.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(fold_accent) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "campanha".to_owned()
    } else {
        out
    }
}

fn fold_accent(c: char) -> impl Iterator<Item = char> {
    let base = match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        'ñ' | 'Ñ' => 'n',
        other => other,
    };
    std::iter::once(base)
}

pub fn list(dir: &Path) -> Vec<Save> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut saves: Vec<Save> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let dir = e.path();
            let text = std::fs::read_to_string(dir.join(META)).ok()?;
            let meta: SaveMeta = ron::from_str(&text).ok()?;
            Some(Save { dir, meta })
        })
        .collect();
    saves.sort_by(|a, b| {
        b.meta
            .last_played
            .cmp(&a.meta.last_played)
            .then_with(|| a.meta.name.cmp(&b.meta.name))
    });
    saves
}

pub fn name_taken(dir: &Path, name: &str) -> bool {
    let s = slug(name);
    list(dir).iter().any(|x| {
        x.meta.name.eq_ignore_ascii_case(name.trim())
            || x.dir.file_name().is_some_and(|f| f == s.as_str())
    })
}

pub fn write(save: &Save) -> std::io::Result<()> {
    std::fs::create_dir_all(&save.dir)?;
    let text = ron::ser::to_string_pretty(&save.meta, ron::ser::PrettyConfig::default())
        .map_err(std::io::Error::other)?;
    let tmp = save.dir.join(format!("{META}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, save.dir.join(META))
}

/// A new campaign with the starting rule of the game's files ([`create_with`]).
pub fn create(saves_dir: &Path, name: &str, seed: u64, start: Date) -> std::io::Result<Save> {
    create_with(saves_dir, name, seed, start, None)
}

/// A new campaign with the starting rule chosen (`SaveMeta::historical_pressure`).
pub fn create_with(
    saves_dir: &Path,
    name: &str,
    seed: u64,
    start: Date,
    historical_pressure: Option<bool>,
) -> std::io::Result<Save> {
    let now = now();
    let save = Save {
        dir: saves_dir.join(slug(name)),
        meta: SaveMeta {
            format: FORMAT,
            name: name.trim().to_owned(),
            scenario: "1925".to_owned(),
            seed,
            player: None,
            date: start,
            created: now,
            last_played: now,
            pinned: Vec::new(),
            historical_pressure,
        },
    };
    write(&save)?;
    Ok(save)
}

/// The game's data with the campaign's starting rule: what every way of opening a campaign
/// loads. `root` holds `assets/` and `data/`.
pub fn game_data(root: &Path, meta: &SaveMeta) -> Result<bf_sim::data::GameData, String> {
    bf_sim::data::GameData::load_starting(root, meta.historical_pressure)
}

/// Whether this build can open a campaign's current state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readable {
    /// It reads, or the campaign has no world yet.
    Yes,
    /// Written by a newer version of the game.
    Newer {
        written_by: String,
        found: u32,
        supported: u32,
    },
    /// Damaged or not a save of this game: the message id of the cause.
    Damaged(&'static str),
}

/// Reads the container of the campaign's `world.lss` (not the world itself) and its format.
pub fn readable(save: &Save) -> Readable {
    let Ok(bytes) = std::fs::read(save.dir.join(WORLD_FILE)) else {
        return Readable::Yes;
    };
    match bf_sim::save_format::inspect(&bytes) {
        Ok(info) if info.readable() => Readable::Yes,
        Ok(info) => Readable::Newer {
            written_by: info.game_version,
            found: info.world_version.unwrap_or(0),
            supported: bf_sim::save_format::WORLD_VERSION,
        },
        Err(e) => Readable::Damaged(damage_key(&e)),
    }
}

/// Message id of why a save's container does not read.
fn damage_key(e: &laplace_schelling::save::SaveError) -> &'static str {
    use laplace_schelling::save::SaveError::*;
    match e {
        NotASave => "saves-cause-not-a-save",
        UnsupportedVersion { .. } => "saves-cause-container-newer",
        Truncated => "saves-cause-truncated",
        ChecksumMismatch => "saves-cause-checksum",
        WrongGame { .. } => "saves-cause-wrong-game",
        _ => "saves-cause-malformed",
    }
}

/// Gives the campaign another name; its folder stays where it is.
pub fn rename(save: &mut Save, name: &str) -> std::io::Result<()> {
    save.meta.name = name.trim().to_owned();
    write(save)
}

pub fn delete(save: &Save) -> std::io::Result<()> {
    // Only remove folders that hold a campaign file, never anything else.
    if save.dir.join(META).is_file() {
        std::fs::remove_dir_all(&save.dir)
    } else {
        Ok(())
    }
}

/// Civil date (UTC) of a Unix timestamp.
pub fn civil_date(secs: u64) -> Date {
    // Howard Hinnant's days_from_civil inverse.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    Date::new((y + i64::from(m <= 2)) as i32, m, d)
}

/// Date, hour and minute of a Unix timestamp on the player's clock (the system's time zone);
/// UTC when the system cannot say.
pub fn local_time(secs: u64) -> (Date, u8, u8) {
    local_tm(secs).unwrap_or_else(|| {
        let t = secs % 86_400;
        (civil_date(secs), (t / 3600) as u8, (t % 3600 / 60) as u8)
    })
}

#[cfg(unix)]
fn local_tm(secs: u64) -> Option<(Date, u8, u8)> {
    let t = libc::time_t::try_from(secs).ok()?;
    // SAFETY: `tm` is plain data, zeroed is a valid value; `localtime_r` writes it and keeps no
    // pointer to it.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let done = unsafe { libc::localtime_r(&t, &mut tm) };
    (!done.is_null()).then(|| from_tm(&tm))
}

#[cfg(windows)]
fn local_tm(secs: u64) -> Option<(Date, u8, u8)> {
    let t = libc::time_t::try_from(secs).ok()?;
    // SAFETY: as above; `localtime_s` returns 0 on success.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let err = unsafe { libc::localtime_s(&mut tm, &t) };
    (err == 0).then(|| from_tm(&tm))
}

#[cfg(not(any(unix, windows)))]
fn local_tm(_: u64) -> Option<(Date, u8, u8)> {
    None
}

#[cfg(any(unix, windows))]
fn from_tm(tm: &libc::tm) -> (Date, u8, u8) {
    (
        Date::new(tm.tm_year + 1900, (tm.tm_mon + 1) as u8, tm.tm_mday as u8),
        tm.tm_hour as u8,
        tm.tm_min as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_fold_accents_and_spaces() {
        assert_eq!(slug("Campanha do Brasil"), "campanha-do-brasil");
        assert_eq!(slug("  São Paulo / 1925 "), "sao-paulo-1925");
        assert_eq!(slug("???"), "campanha");
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_date(0), Date::new(1970, 1, 1));
        assert_eq!(civil_date(1_763_164_800), Date::new(2025, 11, 15));
        assert_eq!(civil_date(951_782_400), Date::new(2000, 2, 29));
    }

    #[test]
    fn local_time_is_within_a_day_of_utc() {
        let secs = 1_763_164_800 + 13 * 3600 + 7 * 60;
        let (d, h, m) = local_time(secs);
        assert!(h < 24 && m < 60);
        let day = |d: Date| d.year * 400 + i32::from(d.month) * 32 + i32::from(d.day);
        assert!((day(d) - day(Date::new(2025, 11, 15))).abs() <= 32);
        // Time zones move whole quarter hours at most.
        assert_eq!(m % 15, 7);
    }

    #[test]
    fn the_starting_rule_round_trips_and_may_be_missing() {
        let dir = std::env::temp_dir().join(format!("bf-saves-rule-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let start = Date::new(1925, 1, 1);
        for rule in [None, Some(false), Some(true)] {
            let mut s = create_with(&dir, "Regra", 7, start, rule).unwrap();
            assert_eq!(list(&dir)[0].meta.historical_pressure, rule);
            // Another name, another country: the rule stays.
            s.meta.player = Some("GER".into());
            rename(&mut s, "Outra").unwrap();
            assert_eq!(list(&dir)[0].meta.historical_pressure, rule);
            // The file of before the field.
            let path = s.dir.join(META);
            let text = std::fs::read_to_string(&path).unwrap();
            let old: Vec<&str> = text
                .lines()
                .filter(|l| !l.contains("historical_pressure"))
                .collect();
            assert_eq!(old.len() + 1, text.lines().count());
            std::fs::write(&path, old.join("\n")).unwrap();
            let read = &list(&dir)[0].meta;
            assert_eq!(read.historical_pressure, None);
            assert_eq!(read.name, "Outra");
            delete(&s).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_list_delete_round_trip() {
        let dir = std::env::temp_dir().join(format!("bf-saves-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = create(&dir, "Teste Ação", 7, Date::new(1925, 1, 1)).unwrap();
        assert!(name_taken(&dir, "teste ação"));
        let all = list(&dir);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].meta, s.meta);
        delete(&all[0]).unwrap();
        assert!(list(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
