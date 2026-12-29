use super::*;
use art::artwork;
fn settle(a: &mut Studio) {
    for _ in 0..500 {
        a.q.tick();
        if !a.q.working() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10))
    }
    panic!("timeout")
}
fn shot(a: &mut Studio, name: &str, w: f32, h: f32) {
    let mut target = cpui::Offscreen::new(w, h, 1.).unwrap();
    let mut ctx = cpui::Context::new(theme(a.dark));
    for _ in 0..9 {
        ctx.frame(&mut target, a);
        settle(a);
    }
    let frame = target.snapshot();
    let bytes: Vec<_> = frame
        .pixels
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();
    std::fs::create_dir_all("screens").unwrap();
    let mut enc = png::Encoder::new(
        std::fs::File::create(format!("screens/{name}.png")).unwrap(),
        frame.width,
        frame.height,
    );
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&bytes)
        .unwrap();
}
#[test]
#[ignore = "renders desktop screenshots"]
fn screenshots() {
    let mut a = Studio::new();
    shot(&mut a, "home", 1060., 730.);
    shot(&mut a, "home-small", 800., 610.);
    shot(&mut a, "preview", 892., 856.);
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let paths = [
        "../tests/fixtures/Abel-Regular.ttf",
        "../tests/fixtures/SourceCodePro-Regular.otf",
        "assets/fraunces.ttf",
        "assets/manrope.ttf",
        "assets/lobster.ttf",
    ]
    .map(|src| {
        let path = dir.join(Path::new(src).file_name().unwrap());
        std::fs::copy(src, &path).unwrap();
        path
    });
    a.q.add(paths.into());
    settle(&mut a);
    assert_eq!(a.q.items.len(), 5);
    shot(&mut a, "queue", 1060., 730.);
    a.dark = true;
    a.q.selected = 2;
    a.sample = 2;
    shot(&mut a, "dark", 1060., 730.);
    a.sample = 0;
    shot(&mut a, "small", 800., 610.);
    a.q.start();
    settle(&mut a);
    a.dark = false;
    shot(&mut a, "done", 1060., 730.);
    assert!(a.q.items.iter().all(|i| i.status == Status::Succeeded));
    let copy = dir.join("Abel-Regular.otf");
    std::fs::copy(dir.join("SourceCodePro-Regular.otf"), &copy).unwrap();
    a.q.clear();
    a.q.options.output_dir = Some(dir.join("Output"));
    a.q.add(vec![
        dir.join("Abel-Regular.ttf"),
        copy,
        dir.join("manrope.ttf"),
    ]);
    settle(&mut a);
    shot(&mut a, "conflict", 800., 610.);
    assert_eq!(
        a.q.items
            .iter()
            .filter(|i| i.status == Status::Failed)
            .count(),
        2
    );
}

#[test]
#[ignore = "regenerate the Windows icon from the CPUI logo"]
fn icon() {
    let logo = artwork::logo();
    let mut data = vec![];
    let mut encoder = png::Encoder::new(&mut data, 128, 128);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(logo.rgba())
        .unwrap();
    let mut ico = vec![0, 0, 1, 0, 1, 0, 128, 128, 0, 0, 1, 0, 32, 0];
    ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend(data);
    std::fs::write("../assets/icons/icon.ico", ico).unwrap()
}
#[test]
fn conflicts_and_remove() {
    let d = tempfile::tempdir().unwrap();
    let mut a = Studio::new();
    let t = d.path().join("演示.ttf");
    let o = t.with_extension("otf");
    std::fs::write(&t, artwork::SANS).unwrap();
    std::fs::write(
        &o,
        include_bytes!("../../tests/fixtures/SourceCodePro-Regular.otf"),
    )
    .unwrap();
    a.q.add(vec![d.path().into()]);
    settle(&mut a);
    assert_eq!(a.q.items.len(), 2);
    assert!(a.q.items.iter().all(|i| i.status == Status::Failed));
    a.q.number = true;
    a.q.rescan();
    settle(&mut a);
    assert!(a.q.items.iter().all(|i| i.status == Status::Queued));
    assert_ne!(a.q.items[0].output, a.q.items[1].output);
    a.q.number = false;
    a.q.remove(0);
    settle(&mut a);
    assert_eq!(a.q.items.len(), 1);
    assert_eq!(a.q.items[0].status, Status::Queued);
    a.q.start();
    settle(&mut a);
    let dst = t.with_extension("woff2");
    assert_eq!(&std::fs::read(&dst).unwrap()[..4], b"wOF2");
    assert!(o.exists());
}
#[test]
fn no_clobber_and_decode() {
    let d = tempfile::tempdir().unwrap();
    let t = d.path().join("font.ttf");
    let mut a = Studio::new();
    std::fs::write(&t, artwork::SERIF).unwrap();
    a.q.add(vec![t.clone()]);
    settle(&mut a);
    a.q.start();
    settle(&mut a);
    a.q.clear();
    a.q.add(vec![t.with_extension("woff2")]);
    settle(&mut a);
    assert_eq!(a.q.items[0].status, Status::Skipped);
    a.q.number = true;
    a.q.rescan();
    settle(&mut a);
    a.q.preview(0);
    settle(&mut a);
    assert!(a.q.previews[&0].is_some());
    a.q.start();
    settle(&mut a);
    assert_eq!(a.q.items[0].status, Status::Succeeded);
    assert!(d.path().join("font (2).ttf").is_file());
    assert_eq!(std::fs::read(t).unwrap(), artwork::SERIF);
}

#[test]
fn retry_keeps_completed_outputs() {
    let d = tempfile::tempdir().unwrap();
    let mut a = Studio::new();
    let first = d.path().join("one.ttf");
    let second = d.path().join("two.ttf");
    for p in [&first, &second] {
        std::fs::write(p, artwork::SANS).unwrap()
    }
    a.q.number = true;
    a.q.add(vec![d.path().into()]);
    settle(&mut a);
    std::fs::remove_file(&second).unwrap();
    a.q.start();
    settle(&mut a);
    assert_eq!(a.q.items[0].status, Status::Succeeded);
    assert_eq!(a.q.items[1].status, Status::Failed);
    std::fs::write(&second, artwork::SANS).unwrap();
    a.q.retry();
    settle(&mut a);
    assert!(a.q.items.iter().all(|i| i.status == Status::Succeeded));
    assert!(!d.path().join("one (2).woff2").exists());
    a.q.number = false;
    a.q.rescan();
    settle(&mut a);
    assert_eq!(a.q.items.len(), 2);
    assert!(a.q.items.iter().all(|i| i.status == Status::Skipped));
}

#[test]
#[ignore = "export desktop artwork for the static 3.0 client"]
fn web_artwork() {
    for (name, image) in [("cover", artwork::cover()), ("icons/icon", artwork::logo())] {
        let (w, h) = image.size();
        let file = std::fs::File::create(format!("../assets/{name}.png")).unwrap();
        let mut enc = png::Encoder::new(file, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::High);
        enc.write_header()
            .unwrap()
            .write_image_data(image.rgba())
            .unwrap();
    }
}
