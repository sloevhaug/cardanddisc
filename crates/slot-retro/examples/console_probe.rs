use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};

const USAGE: &str = "usage: console_probe CORE CONTENT [--system DIR] [--save DIR] [--frames N] \
[--press BUTTON@FROM-TO]... [--dump FILE] [--option KEY=VALUE]...\n\
dump is raw BGRX, convert with ffmpeg -f rawvideo -pix_fmt bgr0 -s WxH -i FILE out.png";

const BUTTONS: [(&str, u16); 14] = [
    ("a", ButtonMask::A),
    ("b", ButtonMask::B),
    ("x", ButtonMask::X),
    ("y", ButtonMask::Y),
    ("l", ButtonMask::L),
    ("r", ButtonMask::R),
    ("l2", ButtonMask::L2),
    ("r2", ButtonMask::R2),
    ("start", ButtonMask::START),
    ("select", ButtonMask::SELECT),
    ("up", ButtonMask::UP),
    ("down", ButtonMask::DOWN),
    ("left", ButtonMask::LEFT),
    ("right", ButtonMask::RIGHT),
];

struct Press {
    bit: u16,
    from: u32,
    to: u32,
}

struct Args {
    core: PathBuf,
    content: PathBuf,
    system: PathBuf,
    save: PathBuf,
    frames: u32,
    presses: Vec<Press>,
    dump: Option<PathBuf>,
    options: Vec<(String, String)>,
}

fn press(spec: &str) -> Result<Press, String> {
    let bad = || format!("--press takes BUTTON@FROM-TO, got {spec}");
    let (name, span) = spec.split_once('@').ok_or_else(bad)?;
    let (from, to) = span.split_once('-').ok_or_else(bad)?;
    let bit = BUTTONS
        .iter()
        .find_map(|(n, bit)| (*n == name).then_some(*bit))
        .ok_or_else(bad)?;
    Ok(Press {
        bit,
        from: from.parse().map_err(|_| bad())?,
        to: to.parse().map_err(|_| bad())?,
    })
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut positional = Vec::new();
    let mut a = Args {
        core: PathBuf::new(),
        content: PathBuf::new(),
        system: PathBuf::from("."),
        save: std::env::temp_dir(),
        frames: 300,
        presses: Vec::new(),
        dump: None,
        options: Vec::new(),
    };
    while let Some(arg) = it.next() {
        let mut next = || it.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--system" => a.system = next()?.into(),
            "--save" => a.save = next()?.into(),
            "--frames" => a.frames = next()?.parse().map_err(|e| format!("{e}"))?,
            "--press" => a.presses.push(press(&next()?)?),
            "--dump" => a.dump = Some(next()?.into()),
            "--option" => {
                let kv = next()?;
                let (k, v) = kv.split_once('=').ok_or("--option takes KEY=VALUE")?;
                a.options.push((k.to_string(), v.to_string()));
            }
            s if s.starts_with('-') => return Err(USAGE.to_string()),
            _ => positional.push(PathBuf::from(arg)),
        }
    }
    let [core, content] = <[PathBuf; 2]>::try_from(positional).map_err(|_| USAGE.to_string())?;
    (a.core, a.content) = (core, content);
    Ok(a)
}

fn held(presses: &[Press], frame: u32) -> ButtonMask {
    ButtonMask(
        presses
            .iter()
            .filter(|p| (p.from..p.to).contains(&frame))
            .fold(0, |mask, p| mask | p.bit),
    )
}

fn run(a: &Args) -> Result<(), Box<dyn Error>> {
    let preset: Vec<(&str, &str)> = a
        .options
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let mut core = LibretroCore::open_preset(&a.core, &a.system, &a.save, &preset)?.native();
    core.load(&a.content)?;
    let av = core.av_info();
    println!(
        "fps {:.4} sample_rate {} start size {:?} aspect {:.4} takes_xy {}",
        av.fps,
        av.sample_rate,
        core.video_size(),
        core.aspect_ratio(),
        core.takes_xy()
    );

    let (mut audio, mut sizes) = (0usize, vec![core.video_size()]);
    for frame in 0..a.frames {
        core.run_frame(held(&a.presses, frame));
        audio += core.take_audio().len() / 2;
        if sizes.last() != Some(&core.video_size()) {
            sizes.push(core.video_size());
        }
    }
    let av = core.av_info();
    let (w, h) = core.video_size();
    let video = core.video_xrgb8888().to_vec();
    println!(
        "ran {} frames: sizes seen {sizes:?} final {w}x{h} aspect {:.4} fps {:.4} rate {}",
        a.frames,
        core.aspect_ratio(),
        av.fps,
        av.sample_rate
    );
    println!(
        "audio {audio} stereo frames, {:.1} per video frame, expected {:.1}",
        audio as f64 / f64::from(a.frames),
        av.sample_rate / av.fps
    );
    let lit = video
        .chunks_exact(4)
        .filter(|p| p[..3] != [0, 0, 0])
        .count();
    println!(
        "frame bytes {} (expected {}), non-black pixels {lit}",
        video.len(),
        w * h * 4
    );
    if let Some(path) = &a.dump {
        std::fs::write(path, &video)?;
        println!("dumped {w}x{h} bgr0 to {}", path.display());
    }

    let state = core.serialize()?;
    core.run_frame(ButtonMask::default());
    let next = core.video_xrgb8888().to_vec();
    for _ in 0..30 {
        core.run_frame(ButtonMask::default());
    }
    core.unserialize(&state)?;
    core.run_frame(ButtonMask::default());
    println!(
        "state {} bytes, replay after unserialize matches: {}",
        state.len(),
        core.video_xrgb8888() == next
    );
    match core.save_ram() {
        Some(mut ram) => {
            ram[0] ^= 0xa5;
            core.load_save_ram(&ram)?;
            println!(
                "save ram {} bytes, write then read back matches: {}",
                ram.len(),
                core.save_ram().as_deref() == Some(ram.as_slice())
            );
        }
        None => println!("no save ram"),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("console_probe: {e}");
            ExitCode::FAILURE
        }
    }
}
