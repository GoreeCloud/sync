//! The door to the rules written in Codi. All `unsafe` code of the proof is in this file.
// SPDX-License-Identifier: Apache-2.0
use anyhow::{Context, Result, bail};
use std::{ffi::c_void, ptr::{null, null_mut}, slice};

#[repr(C)]
struct Text { data: *const u8, len: i64, owner: *mut c_void }
#[repr(C)]
struct RawTrust([u8; 0]);
#[repr(C)]
struct RawPlan([u8; 0]);

unsafe extern "C" {
    fn rules_text_free(t: *mut Text);
    fn rules_safe_name(path: Text, result: *mut Text, error: *mut Text) -> i32;
    fn rules_trust_new(result: *mut *mut RawTrust, error: *mut Text) -> i32;
    fn rules_trust_add(t: *mut RawTrust, name: Text, key: Text, error: *mut Text) -> i32;
    fn rules_trust_check(t: *mut RawTrust, name: Text, key: Text, result: *mut Text, error: *mut Text) -> i32;
    fn rules_trust_free(t: *mut RawTrust);
    fn rules_plan_new(total: i64, part: i64, saved: i64, result: *mut *mut RawPlan, error: *mut Text) -> i32;
    fn rules_plan_count(p: *mut RawPlan, result: *mut i64, error: *mut Text) -> i32;
    fn rules_plan_next(p: *mut RawPlan, result: *mut i64, error: *mut Text) -> i32;
    fn rules_plan_length(p: *mut RawPlan, index: i64, result: *mut i64, error: *mut Text) -> i32;
    fn rules_plan_save(p: *mut RawPlan, index: i64, error: *mut Text) -> i32;
    fn rules_plan_free(p: *mut RawPlan);
}

fn lend(t: &str) -> Text { Text { data: t.as_ptr(), len: t.len() as i64, owner: null_mut() } }
fn empty() -> Text { Text { data: null(), len: 0, owner: null_mut() } }
/// Copies a text that Codi made, and gives it back.
fn keep(mut t: Text) -> String {
    // SAFETY: Codi filled `t`, and it is released exactly once, after the copy.
    unsafe {
        let s = if t.data.is_null() { String::new() } else { String::from_utf8_lossy(slice::from_raw_parts(t.data, t.len as usize)).into_owned() };
        rules_text_free(&mut t);
        s
    }
}
/// Runs one call and turns its error into ours.
fn ask(f: impl FnOnce(*mut Text) -> i32) -> Result<()> {
    let mut e = empty();
    let code = f(&mut e);
    let why = keep(e);
    if code != 0 { bail!("{why}"); }
    Ok(())
}
fn int(n: u64) -> Result<i64> { i64::try_from(n).context("the number is too large") }

pub fn safe_name(path: &str) -> Result<String> {
    let mut out = empty();
    // SAFETY: the borrowed text outlives the call, and both results are valid places.
    ask(|e| unsafe { rules_safe_name(lend(path), &mut out, e) })?;
    Ok(keep(out))
}

pub struct Trust(*mut RawTrust);
impl Trust {
    pub fn new() -> Result<Self> {
        let mut p = null_mut();
        // SAFETY: `p` is a valid place for the result. The same holds for every call below.
        ask(|e| unsafe { rules_trust_new(&mut p, e) })?;
        Ok(Self(p))
    }
    pub fn add(&mut self, name: &str, key: &str) -> Result<()> { ask(|e| unsafe { rules_trust_add(self.0, lend(name), lend(key), e) }) }
    /// known, changed or unknown
    pub fn check(&self, name: &str, key: &str) -> Result<String> {
        let mut out = empty();
        ask(|e| unsafe { rules_trust_check(self.0, lend(name), lend(key), &mut out, e) })?;
        Ok(keep(out))
    }
}
impl Drop for Trust { fn drop(&mut self) { unsafe { rules_trust_free(self.0) } } }

pub struct Plan(*mut RawPlan);
// SAFETY: Codi allows calls from any thread, and this pointer has one owner.
unsafe impl Send for Plan {}
impl Plan {
    pub fn new(total: u64, part: u64, saved: u64) -> Result<Self> {
        let (t, a, s, mut p) = (int(total)?, int(part)?, int(saved)?, null_mut());
        ask(|e| unsafe { rules_plan_new(t, a, s, &mut p, e) })?;
        Ok(Self(p))
    }
    pub fn count(&self) -> Result<u64> { let mut n = 0; ask(|e| unsafe { rules_plan_count(self.0, &mut n, e) })?; Ok(n as u64) }
    pub fn next(&self) -> Result<Option<u64>> { let mut n = 0; ask(|e| unsafe { rules_plan_next(self.0, &mut n, e) })?; Ok(u64::try_from(n).ok()) }
    pub fn length(&self, i: u64) -> Result<u64> { let (i, mut n) = (int(i)?, 0); ask(|e| unsafe { rules_plan_length(self.0, i, &mut n, e) })?; Ok(n as u64) }
    pub fn save(&mut self, i: u64) -> Result<()> { let i = int(i)?; ask(|e| unsafe { rules_plan_save(self.0, i, e) }) }
}
impl Drop for Plan { fn drop(&mut self) { unsafe { rules_plan_free(self.0) } } }
