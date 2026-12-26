//! Safe writing: save a part, then note it, then confirm it. Continue after any stop.
// SPDX-License-Identifier: Apache-2.0
use crate::{hex, rules::Plan};
use anyhow::{Context, Result, bail, ensure};
use rustix::fs::{FlockOperation, RenameFlags};
use sha2::{Digest, Sha256};
use std::{fs::{self, File, OpenOptions}, io::{Read, Seek, SeekFrom, Write}, os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt}, path::{Path, PathBuf}};

pub const PART: u64 = 8 * 1024 * 1024;
/// Number of the part, its BLAKE3 sum, and a check of the note itself.
const NOTE: usize = 48;
const SPARE: u64 = 64 * 1024 * 1024;

pub struct Incoming { dir: PathBuf, work: PathBuf, name: String, data: File, notes: File, size: u64, sum: [u8; 32], named: Option<String>, pub plan: Plan }

fn note(i: u64, h: &[u8; 32]) -> [u8; NOTE] {
    let mut n = [0; NOTE];
    n[..8].copy_from_slice(&i.to_be_bytes());
    n[8..40].copy_from_slice(h);
    let c = blake3::hash(&n[..40]);
    n[40..].copy_from_slice(&c.as_bytes()[..8]);
    n
}
/// For the tests: end here as if the power was cut. Nothing cleans up.
fn cut(at: &str, i: u64) { if std::env::var("SYNC_PROOF_CUT").is_ok_and(|x| x == format!("{at}:{i}")) { std::process::abort(); } }
fn sync_dir(p: &Path) -> Result<()> { Ok(File::open(p)?.sync_all()?) }

impl Incoming {
    pub fn open(dir: &Path, name: &str, size: u64, sum: [u8; 32]) -> Result<Self> {
        let mut id = blake3::Hasher::new();
        id.update(&size.to_be_bytes()).update(&sum).update(name.as_bytes());
        let work = dir.join(".sync-incoming").join(&id.finalize().to_hex()[..32]);
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&work)?;
        let open = |n: &str| OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32).open(work.join(n));
        let mut notes = open("notes")?;
        // The system lets go of this lock when the program ends, whatever the reason was.
        rustix::fs::flock(&notes, FlockOperation::NonBlockingLockExclusive).ok().context("this file is already arriving")?;
        // The power went out after the file got its name, but before we cleaned up.
        let named = fs::read_to_string(work.join("name")).ok().filter(|n| !work.join("data").exists() && dir.join(n).is_file());
        if let Some(n) = &named {
            let data = File::open(dir.join(n))?;
            let count = Plan::new(size, PART, 0)?.count()?;
            return Ok(Self { dir: dir.into(), work, name: name.into(), data, notes, size, sum, named, plan: Plan::new(size, PART, count)? });
        }
        let data = open("data")?;
        sync_dir(&work)?;
        let mut all = vec![];
        notes.read_to_end(&mut all)?;
        let mut saved = 0u64;
        let probe = Plan::new(size, PART, 0)?;
        for n in all.chunks(NOTE) {
            if n.len() < NOTE || saved >= probe.count()? { break; }
            let mut b = vec![0; probe.length(saved)? as usize];
            // Only what is noted, readable and unchanged is used again.
            if data.read_exact_at(&mut b, saved * PART).is_err() || n != note(saved, blake3::hash(&b).as_bytes()) { break; }
            saved += 1;
        }
        notes.set_len(saved * NOTE as u64)?;
        notes.seek(SeekFrom::End(0))?;
        data.set_len((saved * PART).min(size))?;
        let v = rustix::fs::fstatvfs(&data)?;
        let (free, need) = (v.f_bavail * v.f_frsize, size - (saved * PART).min(size));
        ensure!(free >= need.saturating_add(SPARE), "not enough space: {} MB more needed", (need + SPARE - free).div_ceil(1_000_000));
        Ok(Self { dir: dir.into(), work, name: name.into(), data, notes, size, sum, named: None, plan: Plan::new(size, PART, saved)? })
    }
    pub fn save(&mut self, i: u64, b: &[u8], h: [u8; 32]) -> Result<()> {
        ensure!(blake3::hash(b).as_bytes() == &h, "part {i} was damaged on the way");
        cut("before", i);
        self.data.write_all_at(b, i * PART)?;
        self.data.sync_data()?;
        cut("saved", i);
        let n = note(i, &h);
        if std::env::var("SYNC_PROOF_CUT").is_ok_and(|x| x == format!("half-note:{i}")) { self.notes.write_all(&n[..20])?; self.notes.sync_data()?; std::process::abort(); }
        self.notes.write_all(&n)?;
        self.notes.sync_data()?;
        cut("noted", i);
        self.plan.save(i)
    }
    /// Reads everything back from disk before the file gets its name. Never replaces another file.
    pub fn finish(self) -> Result<String> {
        cut("end", 0);
        let (mut h, mut at) = (Sha256::new(), 0u64);
        ensure!(self.data.metadata()?.len() == self.size, "the size is wrong");
        while at < self.size { let mut b = vec![0; (self.size - at).min(PART) as usize]; self.data.read_exact_at(&mut b, at)?; h.update(&b); at += b.len() as u64; }
        if <[u8; 32]>::from(h.finalize()) != self.sum { self.notes.set_len(0)?; let _ = fs::remove_file(self.work.join("name")); bail!("the checksum {} does not match, it starts again", hex(&self.sum)); }
        if let Some(n) = self.named { fs::remove_dir_all(&self.work)?; return Ok(n); }
        let target = self.dir.join(&self.name);
        let parent = target.parent().context("no folder")?;
        make_inside(&self.dir, parent)?;
        for n in 1..1000 {
            let to = if n == 1 { target.clone() } else {
                let (stem, end) = (target.file_stem().unwrap_or_default().to_string_lossy(), target.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
                target.with_file_name(format!("{stem} ({n}){end}"))
            };
            let short = to.strip_prefix(&self.dir)?.to_string_lossy().into_owned();
            let mut f = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(self.work.join("name"))?;
            f.write_all(short.as_bytes())?;
            f.sync_all()?;
            sync_dir(&self.work)?;
            match rustix::fs::renameat_with(rustix::fs::CWD, self.work.join("data"), rustix::fs::CWD, &to, RenameFlags::NOREPLACE) {
                Ok(()) => {
                    sync_dir(parent)?;
                    cut("named", 0);
                    fs::remove_dir_all(&self.work)?;
                    return Ok(short);
                }
                Err(rustix::io::Errno::EXIST) => continue,
                Err(e) => return Err(e.into()),
            }
        }
        bail!("too many files with this name")
    }
}
/// Creates the folders one by one, and refuses a link that would lead outside.
fn make_inside(root: &Path, to: &Path) -> Result<()> {
    let mut p = root.to_path_buf();
    for c in to.strip_prefix(root)?.components() {
        p.push(c);
        match fs::symlink_metadata(&p) {
            Ok(m) => ensure!(m.is_dir(), "a link or file is in the way of the folder"),
            Err(_) => fs::create_dir(&p)?,
        }
    }
    Ok(())
}
