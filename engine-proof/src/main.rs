//! Engine proof for GoreeCloud Sync. Not a product: it has no screens and its format will change.
//! iroh carries the connection, Codi decides, and this file joins both and writes to disk.
// SPDX-License-Identifier: Apache-2.0
mod rules;
mod store;

use anyhow::{Context, Result, anyhow, bail, ensure};
use iroh::{
    Endpoint, EndpointAddr, PublicKey, RelayMode, RelayUrl, SecretKey, TransportAddr,
    endpoint::{Connection, RecvStream, SendStream, presets},
};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, io::{Read, Write}, net::SocketAddr, os::unix::fs::{FileExt, OpenOptionsExt}, path::{Path, PathBuf}, time::{Duration, Instant}};
use store::{Incoming, PART};

const ALPN: &[u8] = b"goreecloud/sync-proof/0";
const MAX_FRAME: u32 = 64 * 1024;

struct Args { flags: HashMap<String, String>, rest: Vec<String> }
impl Args {
    fn read() -> Self {
        let (mut flags, mut rest, mut it) = (HashMap::new(), vec![], std::env::args().skip(1));
        while let Some(a) = it.next() {
            match a.strip_prefix("--") {
                Some(k) => { flags.insert(k.to_string(), it.next().unwrap_or_default()); }
                None => rest.push(a),
            }
        }
        Self { flags, rest }
    }
    fn get(&self, k: &str) -> Result<&str> { self.flags.get(k).map(String::as_str).with_context(|| format!("--{k} is missing")) }
}

struct Home { dir: PathBuf, name: String }
impl Home {
    fn open(a: &Args) -> Result<Self> {
        let dir = PathBuf::from(a.get("home")?);
        fs::create_dir_all(&dir)?;
        Ok(Self { dir, name: a.get("name").unwrap_or("Unnamed").to_string() })
    }
    fn key(&self) -> Result<SecretKey> {
        let path = self.dir.join("device.key");
        if !path.exists() {
            let mut f = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?;
            f.write_all(&SecretKey::generate().to_bytes())?;
            f.sync_all()?;
        }
        let b: [u8; 32] = fs::read(&path)?.try_into().map_err(|_| anyhow!("the key file is damaged"))?;
        Ok(SecretKey::from_bytes(&b))
    }
    fn trust(&self) -> Result<rules::Trust> {
        let mut t = rules::Trust::new()?;
        for line in fs::read_to_string(self.dir.join("trusted.tsv")).unwrap_or_default().lines() {
            let (key, name) = line.split_once('\t').context("the list of devices is damaged")?;
            t.add(name, key)?;
        }
        Ok(t)
    }
    fn remember(&self, name: &str, key: &PublicKey) -> Result<()> {
        self.trust()?.add(name, &hex(key.as_bytes()))?;
        let mut f = fs::OpenOptions::new().create(true).append(true).mode(0o600).open(self.dir.join("trusted.tsv"))?;
        writeln!(f, "{}\t{name}", hex(key.as_bytes()))?;
        Ok(f.sync_all()?)
    }
}

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

async fn endpoint(home: &Home, a: &Args) -> Result<Endpoint> {
    // Minimal: none of the maker's relays, name servers or lookups.
    let relay = match a.flags.get("relay") {
        Some(u) => RelayMode::custom([u.parse::<RelayUrl>()?]),
        None => RelayMode::Disabled,
    };
    let mut b = Endpoint::builder(presets::Minimal).secret_key(home.key()?).alpns(vec![ALPN.to_vec()]).relay_mode(relay);
    if let Some(p) = a.flags.get("port") { b = b.bind_addr(format!("0.0.0.0:{p}")).map_err(|e| anyhow!("{e}"))?; }
    if a.flags.contains_key("relay-only") { b = b.clear_ip_transports(); }
    b.bind().await.map_err(|e| anyhow!("{e:#}"))
}

fn target(a: &Args) -> Result<EndpointAddr> {
    let id: PublicKey = a.get("to")?.parse().map_err(|_| anyhow!("--to needs a device key"))?;
    let mut addrs: Vec<TransportAddr> = vec![];
    for x in a.flags.get("at").map(String::as_str).unwrap_or("").split(',').filter(|x| !x.is_empty()) { addrs.push(TransportAddr::Ip(x.parse::<SocketAddr>()?)); }
    if let Some(u) = a.flags.get("relay") { addrs.push(TransportAddr::Relay(u.parse::<RelayUrl>()?)); }
    Ok(EndpointAddr::from_parts(id, addrs))
}

async fn put(s: &mut SendStream, kind: u8, body: &[u8]) -> Result<()> {
    ensure!(body.len() <= MAX_FRAME as usize, "message too large");
    let mut b = Vec::with_capacity(5 + body.len());
    b.push(kind);
    b.extend((body.len() as u32).to_be_bytes());
    b.extend(body);
    Ok(s.write_all(&b).await?)
}
async fn take(r: &mut RecvStream) -> Result<(u8, Vec<u8>)> {
    let mut h = [0u8; 5];
    r.read_exact(&mut h).await?;
    let n = u32::from_be_bytes(h[1..].try_into()?);
    ensure!(n <= MAX_FRAME, "message too large");
    let mut b = vec![0; n as usize];
    r.read_exact(&mut b).await?;
    if h[0] == b'X' { bail!("refused: {}", String::from_utf8_lossy(&b)); }
    Ok((h[0], b))
}
async fn expect(r: &mut RecvStream, kind: u8) -> Result<Vec<u8>> {
    let (k, b) = take(r).await?;
    ensure!(k == kind, "unexpected message");
    Ok(b)
}
fn text(b: &[u8]) -> Result<String> {
    let t = std::str::from_utf8(b)?;
    ensure!(!t.is_empty() && t.len() <= 64 && !t.chars().any(char::is_control), "not a plain name");
    Ok(t.to_string())
}

// Comparing numbers as Bluetooth's numeric comparison does it: the answering side commits to its
// random value before it sees the other one, so nobody in between can search for matching digits.
fn commit(a: &PublicKey, b: &PublicKey, nb: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("GoreeCloud Sync proof 2026-12-26 pairing commitment");
    h.update(a.as_bytes()).update(b.as_bytes()).update(nb);
    *h.finalize().as_bytes()
}
fn digits(a: &PublicKey, b: &PublicKey, na: &[u8], nb: &[u8]) -> String {
    let mut h = blake3::Hasher::new_derive_key("GoreeCloud Sync proof 2026-12-26 pairing numbers");
    h.update(a.as_bytes()).update(b.as_bytes()).update(na).update(nb);
    let n = u64::from_be_bytes(h.finalize().as_bytes()[..8].try_into().unwrap()) % 1_000_000;
    format!("{:03} {:03}", n / 1000, n % 1000)
}
fn random() -> Result<[u8; 32]> {
    let mut b = [0; 32];
    getrandom::fill(&mut b).map_err(|e| anyhow!("no random numbers: {e}"))?;
    Ok(b)
}
fn agreed(a: &Args, shown: &str) -> bool {
    println!("NUMBERS {shown}");
    a.flags.get("numbers").is_some_and(|x| x == "yes" || x == shown)
}

async fn pair(home: &Home, a: &Args) -> Result<()> {
    let ep = endpoint(home, a).await?;
    let conn = ep.connect(target(a)?, ALPN).await.map_err(|e| anyhow!("{e:#}"))?;
    let (me, other) = (ep.id(), conn.remote_id());
    let (mut s, mut r) = conn.open_bi().await?;
    put(&mut s, b'P', home.name.as_bytes()).await?;
    let c = expect(&mut r, b'C').await?;
    let na = random()?;
    put(&mut s, b'N', &na).await?;
    let nb = expect(&mut r, b'N').await?;
    ensure!(nb.len() == 32 && c == commit(&me, &other, &nb), "the other device broke its promise");
    let name = text(&expect(&mut r, b'P').await?)?;
    if !agreed(a, &digits(&me, &other, &na, &nb)) {
        put(&mut s, b'X', b"the numbers were not confirmed").await?;
        s.finish()?;
        let _ = s.stopped().await;
        bail!("not paired");
    }
    put(&mut s, b'Y', b"").await?;
    expect(&mut r, b'Y').await?;
    home.remember(&name, &other)?;
    println!("PAIRED {name}");
    conn.close(0u32.into(), b"done");
    ep.close().await;
    Ok(())
}
async fn answer_pair(home: &Home, a: &Args, conn: &Connection, me: PublicKey, name: &str, s: &mut SendStream, r: &mut RecvStream) -> Result<()> {
    let other = conn.remote_id();
    ensure!(home.trust()?.check(name, &hex(other.as_bytes()))? != "changed", "another device already has this name");
    let nb = random()?;
    put(s, b'C', &commit(&other, &me, &nb)).await?;
    let na = expect(r, b'N').await?;
    ensure!(na.len() == 32, "unexpected message");
    put(s, b'N', &nb).await?;
    put(s, b'P', home.name.as_bytes()).await?;
    ensure!(agreed(a, &digits(&other, &me, &na, &nb)), "the numbers were not confirmed");
    expect(r, b'Y').await?;
    home.remember(name, &other)?;
    put(s, b'Y', b"").await?;
    println!("PAIRED {name}");
    Ok(())
}

/// A real file, or `gen:<bytes>:<seed>`, which makes the same bytes every time without using disk space.
enum Source { File(fs::File, u64), Made(u64, [u8; 32]) }
impl Source {
    fn open(t: &str) -> Result<Self> {
        if let Some(x) = t.strip_prefix("gen:") {
            let (n, seed) = x.split_once(':').context("gen:<bytes>:<seed>")?;
            return Ok(Self::Made(n.parse()?, *blake3::hash(seed.as_bytes()).as_bytes()));
        }
        let f = fs::File::open(t)?;
        let n = f.metadata()?.len();
        Ok(Self::File(f, n))
    }
    fn len(&self) -> u64 { match self { Self::File(_, n) | Self::Made(n, _) => *n } }
    fn read(&self, at: u64, len: usize) -> Result<Vec<u8>> {
        let mut b = vec![0; len];
        match self {
            Self::File(f, _) => f.read_exact_at(&mut b, at)?,
            Self::Made(_, k) => { let mut o = blake3::Hasher::new_keyed(k).finalize_xof(); o.set_position(at); o.read_exact(&mut b)?; }
        }
        Ok(b)
    }
    fn sha256(&self) -> Result<[u8; 32]> {
        let (mut h, mut at) = (Sha256::new(), 0);
        while at < self.len() { let n = (self.len() - at).min(PART) as usize; h.update(self.read(at, n)?); at += n as u64; }
        Ok(h.finalize().into())
    }
}

async fn send(home: &Home, a: &Args) -> Result<()> {
    let src = Source::open(a.rest.get(1).context("which file?")?)?;
    let name = a.get("as")?;
    let sum = src.sha256()?;
    println!("SENDING {name} {} bytes sha256 {}", src.len(), hex(&sum));
    let ep = endpoint(home, a).await?;
    let (began, patience) = (Instant::now(), Duration::from_secs(a.flags.get("patience").map_or(Ok(60), |x| x.parse())?));
    // Only for tests that need time to interfere.
    let slow = a.flags.get("slow").map_or(Ok(0), |x| x.parse())?;
    let (mut lost, mut last) = (0, Instant::now());
    loop {
        match try_send(home, &ep, target(a)?, &src, (name, &sum, slow), &mut last).await {
            Ok(way) => { println!("DONE in {:.1} s, connection lost {lost} times, way {way}", began.elapsed().as_secs_f64()); break; }
            Err(e) if e.to_string().starts_with("refused") => return Err(e),
            Err(e) => {
                lost += 1;
                println!("LOST {e:#}");
                ensure!(last.elapsed() < patience, "gave up");
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
    ep.close().await;
    Ok(())
}
async fn try_send(home: &Home, ep: &Endpoint, to: EndpointAddr, src: &Source, (name, sum, slow): (&str, &[u8; 32], u64), last: &mut Instant) -> Result<String> {
    let conn = tokio::time::timeout(Duration::from_secs(10), ep.connect(to, ALPN)).await?.map_err(|e| anyhow!("{e:#}"))?;
    let (mut s, mut r) = conn.open_bi().await?;
    // The receiver has to know this key before it hears anything about the file.
    put(&mut s, b'H', home.name.as_bytes()).await?;
    expect(&mut r, b'K').await?;
    let mut offer = src.len().to_be_bytes().to_vec();
    offer.extend(sum);
    offer.extend(name.as_bytes());
    put(&mut s, b'O', &offer).await?;
    let saved = u64::from_be_bytes(expect(&mut r, b'R').await?.as_slice().try_into()?);
    let mut plan = rules::Plan::new(src.len(), PART, saved)?;
    println!("START at part {saved} of {}", plan.count()?);
    let hears = async {
        loop {
            match take(&mut r).await? {
                (b'A', _) => *last = Instant::now(),
                (b'D', b) => return anyhow::Ok(String::from_utf8_lossy(&b).into_owned()),
                _ => bail!("unexpected message"),
            }
        }
    };
    let sends = async {
        while let Some(i) = plan.next()? {
            let data = src.read(i * PART, plan.length(i)? as usize)?;
            let mut h = i.to_be_bytes().to_vec();
            h.extend((data.len() as u32).to_be_bytes());
            h.extend(blake3::hash(&data).as_bytes());
            s.write_all(&h).await?;
            s.write_all(&data).await?;
            plan.save(i)?;
            if slow > 0 { tokio::time::sleep(Duration::from_millis(slow)).await; }
        }
        s.finish()?;
        std::future::pending::<Result<()>>().await
    };
    let kept = tokio::select! { x = hears => x?, x = sends => { x?; unreachable!() } };
    println!("KEPT AS {kept}");
    let way = conn.paths().iter().filter(|p| p.is_selected()).map(|p| format!("{:?}", p.remote_addr())).collect::<Vec<_>>().join(" ");
    conn.close(0u32.into(), b"done");
    Ok(way)
}

async fn listen(home: &Home, a: &Args) -> Result<()> {
    let ep = endpoint(home, a).await?;
    let dir = PathBuf::from(a.get("dir")?);
    if a.flags.contains_key("relay") { ep.online().await; }
    println!("READY {} {:?}", ep.id(), ep.bound_sockets());
    while let Some(incoming) = ep.accept().await {
        let conn = match incoming.await { Ok(c) => c, Err(e) => { println!("NO CONNECTION {e:#}"); continue; } };
        // One at a time is enough for the proof.
        if let Err(e) = answer(home, a, &conn, ep.id(), &dir).await { println!("STOPPED {e:#}"); }
    }
    Ok(())
}
async fn answer(home: &Home, a: &Args, conn: &Connection, me: PublicKey, dir: &Path) -> Result<()> {
    let (mut s, mut r) = tokio::time::timeout(Duration::from_secs(10), conn.accept_bi()).await??;
    let done = async {
        let (kind, b) = take(&mut r).await?;
        let name = text(&b)?;
        match kind {
            b'P' => answer_pair(home, a, conn, me, &name, &mut s, &mut r).await,
            b'H' => {
                match home.trust()?.check(&name, &hex(conn.remote_id().as_bytes()))?.as_str() {
                    "known" => receive(&mut s, &mut r, dir).await,
                    "changed" => bail!("this name belongs to another key"),
                    _ => bail!("this device is not paired"),
                }
            }
            _ => bail!("unexpected message"),
        }
    }.await;
    if let Err(e) = &done {
        let _ = put(&mut s, b'X', e.to_string().as_bytes()).await;
    }
    let _ = s.finish();
    let _ = tokio::time::timeout(Duration::from_secs(3), s.stopped()).await;
    done
}
async fn receive(s: &mut SendStream, r: &mut RecvStream, dir: &Path) -> Result<()> {
    put(s, b'K', b"").await?;
    let o = expect(r, b'O').await?;
    ensure!(o.len() > 40, "unexpected message");
    let (size, sum) = (u64::from_be_bytes(o[..8].try_into()?), <[u8; 32]>::try_from(&o[8..40])?);
    let name = rules::safe_name(std::str::from_utf8(&o[40..])?)?;
    let mut inc = Incoming::open(dir, &name, size, sum)?;
    println!("RECEIVING {name} from part {} of {}", inc.plan.next()?.unwrap_or(inc.plan.count()?), inc.plan.count()?);
    put(s, b'R', &inc.plan.next()?.unwrap_or(inc.plan.count()?).to_be_bytes()).await?;
    while let Some(want) = inc.plan.next()? {
        let mut h = [0u8; 44];
        r.read_exact(&mut h).await?;
        let (i, n) = (u64::from_be_bytes(h[..8].try_into()?), u32::from_be_bytes(h[8..12].try_into()?));
        ensure!(i == want && u64::from(n) == inc.plan.length(i)?, "a wrong part came");
        let mut data = vec![0; n as usize];
        r.read_exact(&mut data).await?;
        inc.save(i, &data, h[12..44].try_into()?)?;
        put(s, b'A', &i.to_be_bytes()).await?;
    }
    let kept = inc.finish()?;
    println!("RECEIVED {kept} sha256 {}", hex(&sum));
    put(s, b'D', kept.as_bytes()).await
}

#[tokio::main]
async fn main() -> Result<()> {
    let a = Args::read();
    match a.rest.first().map(String::as_str) {
        Some("id") => { println!("{}", Home::open(&a)?.key()?.public()); Ok(()) }
        Some("pair") => pair(&Home::open(&a)?, &a).await,
        Some("send") => send(&Home::open(&a)?, &a).await,
        Some("listen") => listen(&Home::open(&a)?, &a).await,
        Some("name") => { println!("{}", rules::safe_name(a.rest.get(1).context("which name?")?)?); Ok(()) }
        _ => bail!("sync-proof id | listen | pair | send <file> | name <path>"),
    }
}
