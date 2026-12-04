//! Generator situs portofolio statis. Hanya std, tanpa crate eksternal.
//! Jalankan: `cargo run` lalu buka `dist/index.html`.
//! Semua konten yang perlu Anda ganti ada di blok KONTEN di bawah.

use std::fs;
use std::path::Path;

// ---------- KONTEN (ganti dengan data asli Anda) ----------
const NAME: &str = "Muhammad Setyo Adzikri";
const EMAIL: &str = "xenzzsetting.business@gmail.com";
const ROLE: &str = "Full-Stack Developer";

struct Project {
    name: &'static str,
    year: &'static str,
    stack: &'static str,
    desc: &'static str,
    url: Option<&'static str>,
    // Path relatif dari dist/, mis. Some("img/proyek-1.jpg"). Taruh file di assets/img/.
    image: Option<&'static str>,
    alt: &'static str,
}

// Foto profil opsional untuk halaman Tentang, mis. Some("img/foto.jpg"). None = tidak tampil.
const PHOTO: Option<&str> = None;
const PHOTO_ALT: &str = "Foto profil Muhammad Setyo Adzikri";

// Placeholder jujur: ganti dengan proyek nyata. Daftar kosong menampilkan empty state.
const PROJECTS: &[Project] = &[
    Project { name: "Proyek contoh pertama", year: "2026", stack: "Rust", desc: "Ganti dengan satu kalimat tentang masalah yang diselesaikan dan hasilnya.", url: None, image: None, alt: "" },
    Project { name: "Proyek contoh kedua", year: "2025", stack: "HTML, CSS, JavaScript", desc: "Ganti dengan deskripsi proyek nyata dan peran Anda di dalamnya.", url: None, image: None, alt: "" },
    Project { name: "Proyek contoh ketiga", year: "2025", stack: "Linux, Shell", desc: "Tambahkan tautan repositori atau demo lewat kolom url agar baris ini bisa diklik.", url: None, image: None, alt: "" },
];

// (kelompok, [(nama, konteks)]) : sesuaikan dengan keahlian yang benar-benar Anda kuasai.
const SKILLS: &[(&str, &[(&str, &str)])] = &[
    ("Bahasa", &[
        ("Rust", "Alat bantu, layanan, dan generator situs ini."),
        ("JavaScript", "Interaksi ringan di browser tanpa framework."),
    ]),
    ("Antarmuka", &[
        ("HTML dan CSS", "Struktur semantik, layout responsif, animasi CSS."),
        ("Aksesibilitas", "Navigasi keyboard, kontras, dan teks alternatif."),
    ]),
    ("Alur kerja", &[
        ("Git", "Riwayat perubahan yang bersih dan mudah ditinjau."),
        ("Linux", "Pengembangan dan deployment sehari-hari."),
    ]),
];

const NAV: [(&str, &str); 5] = [
    ("index.html", "Beranda"),
    ("about.html", "Tentang"),
    ("skills.html", "Keahlian"),
    ("projects.html", "Proyek"),
    ("contact.html", "Kontak"),
];

const CSS: &str = include_str!("../assets/style.css");
const JS: &str = include_str!("../assets/app.js");

const TEMPLATE: &str = r##"<!doctype html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>@TITLE@</title>
<meta name="description" content="@DESC@">
<meta name="color-scheme" content="dark">
<link rel="stylesheet" href="style.css">
<script>document.documentElement.classList.add('js')</script>
</head>
<body>
<a class="skip" href="#main">Lewati ke konten</a>
<header>
  <div class="wrap">
    <a class="brand" href="index.html">@NAME@</a>
    <button class="menu" type="button" aria-expanded="false" aria-controls="nav">Menu</button>
    <nav id="nav" aria-label="Utama">@NAV@</nav>
  </div>
</header>
<main id="main">
@BODY@
</main>
<footer>
  <div class="wrap">
    <span>&copy; 2026 @NAME@</span>
    <span>Dibangun dengan Rust</span>
  </div>
</footer>
<dialog id="lb" aria-label="Pratinjau gambar"><button class="btn x" type="button">Tutup</button><img width="1280" height="800" alt=""></dialog>
<script src="app.js" defer></script>
</body>
</html>
"##;

fn shell(file: &str, title: &str, desc: &str, body: &str) -> String {
    let mut nav = String::new();
    for (href, label) in NAV.iter() {
        let cur = if *href == file { " aria-current=\"page\"" } else { "" };
        nav.push_str(&format!("<a href=\"{}\"{}>{}</a>", href, cur, label));
    }
    TEMPLATE
        .replace("@TITLE@", &format!("{} | {}", title, NAME))
        .replace("@DESC@", desc)
        .replace("@NAV@", &nav)
        .replace("@BODY@", body)
        .replace("@NAME@", NAME)
}

fn shot(p: &Project) -> String {
    match p.image {
        Some(src) => format!(
            "<button type=\"button\" class=\"shot\" data-zoom=\"{src}\" data-alt=\"{alt}\" aria-label=\"Perbesar gambar proyek {name}\"><img src=\"{src}\" alt=\"{alt}\" width=\"1280\" height=\"800\" loading=\"lazy\" decoding=\"async\"></button>",
            src = src, alt = p.alt, name = p.name
        ),
        None => "<div class=\"shot ph\"><p>Screenshot belum dipasang. Taruh gambar di assets/img, lalu isi kolom image pada proyek ini.</p></div>".to_string(),
    }
}

fn cases(limit: usize, h: &str) -> String {
    if PROJECTS.is_empty() {
        return "<div class=\"empty\"><p>Belum ada proyek yang ditampilkan. Tambahkan entri pada daftar PROJECTS di src/main.rs.</p></div>".to_string();
    }
    let mut out = String::new();
    for p in PROJECTS.iter().take(limit) {
        let link = match p.url {
            Some(u) => format!("<p><a class=\"mail\" href=\"{}\" target=\"_blank\" rel=\"noopener\">Buka proyek</a></p>", u),
            None => String::new(),
        };
        out.push_str(&format!(
            "<article class=\"case\"><div class=\"fig\" data-reveal>{}</div><div class=\"cap\"><p class=\"yr\">{}</p><{h}>{}</{h}><p>{}</p><p class=\"stk\">{}</p>{}</div></article>",
            shot(p), p.year, p.name, p.desc, p.stack, link, h = h
        ));
    }
    out
}

fn photo() -> String {
    match PHOTO {
        Some(src) => format!("<figure class=\"photo\"><img src=\"{}\" alt=\"{}\" width=\"800\" height=\"1000\" loading=\"lazy\" decoding=\"async\"></figure>", src, PHOTO_ALT),
        None => String::new(),
    }
}

fn home() -> String {
    format!(
        r#"<div class="wrap">
<section class="hero">
  <h1><span class="ln"><span style="--i:0">Saya membangun perangkat lunak</span></span><span class="ln"><span style="--i:1">yang rapi, cepat, dan mudah dirawat.</span></span></h1>
  <p class="lead">{name}, {role}. Saya mengerjakan sistem dari sisi server sampai antarmuka, dengan fokus pada kode yang bisa dibaca orang lain enam bulan kemudian.</p>
  <div class="actions"><a class="btn" href="projects.html">Lihat proyek</a><a class="btn ghost" href="contact.html">Kirim pesan</a></div>
  <span class="rule" data-reveal></span>
</section>
<section class="block" style="padding-top:0">
  <div class="head"><h2>Proyek terbaru</h2></div>
  {rows}
  <p style="margin-top:1.75rem"><a class="mail" href="projects.html">Semua proyek</a></p>
</section>
</div>"#,
        name = NAME,
        role = ROLE,
        rows = cases(2, "h3")
    )
}

fn about() -> String {
    r#"<div class="wrap">
<section class="hero" style="padding-bottom:3rem">
  <h1><span class="ln"><span style="--i:0">Tentang saya</span></span></h1>
  <span class="rule" data-reveal style="margin-top:3rem"></span>
</section>
<section class="block" style="padding-top:0">
  <div class="split">
    <div><h2>Latar belakang</h2>@PHOTO@</div>
    <div>
      <p class="lead">Ganti paragraf ini dengan ringkasan singkat tentang Anda: latar belakang, bidang yang ditekuni, dan hal yang sedang dipelajari.</p>
      <p class="muted">Tulis dua atau tiga kalimat lagi bila perlu. Cukup konkret: sebut jenis sistem yang pernah dibangun dan peran Anda.</p>
    </div>
  </div>
</section>
<section class="block" style="padding-top:0">
  <div class="split">
    <h2>Cara kerja</h2>
    <div>
      <p><strong>Mulai dari masalahnya.</strong> Alat dipilih setelah kebutuhan jelas, bukan sebaliknya.</p>
      <p><strong>Sederhana dulu.</strong> Solusi paling kecil yang berfungsi, lalu dirapikan.</p>
      <p><strong>Dapat dirawat.</strong> Nama yang jelas, komentar hanya untuk alasan, dan pengujian pada bagian yang berisiko.</p>
    </div>
  </div>
</section>
</div>"#.replace("@PHOTO@", &photo())
}

fn skills() -> String {
    let mut groups = String::new();
    for (g, items) in SKILLS.iter() {
        let mut li = String::new();
        for (n, c) in items.iter() {
            li.push_str(&format!("<li><strong>{}</strong><span class=\"muted\">{}</span></li>", n, c));
        }
        groups.push_str(&format!("<div class=\"g\"><dt>{}</dt><dd><ul>{}</ul></dd></div>", g, li));
    }
    format!(
        r#"<div class="wrap">
<section class="hero" style="padding-bottom:3rem">
  <h1><span class="ln"><span style="--i:0">Keahlian dan teknologi</span></span></h1>
  <p class="lead">Yang saya pakai sehari-hari, beserta konteks pemakaiannya.</p>
  <span class="rule" data-reveal style="margin-top:3rem"></span>
</section>
<section class="block" style="padding-top:0"><dl class="dl">{}</dl></section>
</div>"#,
        groups
    )
}

fn projects() -> String {
    format!(
        r#"<div class="wrap">
<section class="hero" style="padding-bottom:3rem">
  <h1><span class="ln"><span style="--i:0">Proyek</span></span></h1>
  <p class="lead">Pekerjaan yang bisa dilihat. Baris dengan tautan dapat dibuka langsung.</p>
  <span class="rule" data-reveal style="margin-top:3rem"></span>
</section>
<section class="block" style="padding-top:0">{}</section>
</div>"#,
        cases(PROJECTS.len(), "h2")
    )
}

fn contact() -> String {
    format!(
        r#"<div class="wrap">
<section class="hero" style="padding-bottom:3rem">
  <h1><span class="ln"><span style="--i:0">Kontak</span></span></h1>
  <p class="lead">Ceritakan kebutuhan Anda. Atau tulis langsung ke <a class="mail" href="mailto:{email}">{email}</a>.</p>
  <span class="rule" data-reveal style="margin-top:3rem"></span>
</section>
<section class="block" style="padding-top:0">
<form id="form" data-to="{email}" novalidate>
  <div><label for="nama">Nama</label><input id="nama" name="nama" type="text" autocomplete="name" required></div>
  <div><label for="surel">Email</label><input id="surel" name="surel" type="email" autocomplete="email" required></div>
  <div><label for="pesan">Pesan</label><textarea id="pesan" name="pesan" required></textarea></div>
  <p id="status" role="status" aria-live="polite"></p>
  <div><button class="btn" type="submit">Kirim lewat email</button></div>
</form>
</section>
</div>"#,
        email = EMAIL
    )
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.exists() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if entry.file_name() != "LIHAT-INI.txt" {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let out = Path::new("dist");
    fs::create_dir_all(out)?;
    let pages: [(&str, &str, &str, String); 5] = [
        ("index.html", "Beranda", "Portofolio software developer: proyek, keahlian, dan kontak.", home()),
        ("about.html", "Tentang", "Latar belakang dan cara kerja.", about()),
        ("skills.html", "Keahlian", "Teknologi yang dipakai sehari-hari.", skills()),
        ("projects.html", "Proyek", "Daftar proyek.", projects()),
        ("contact.html", "Kontak", "Hubungi lewat formulir atau email.", contact()),
    ];
    for (file, title, desc, body) in pages.iter() {
        fs::write(out.join(file), shell(file, title, desc, body))?;
    }
    fs::write(out.join("style.css"), CSS)?;
    fs::write(out.join("app.js"), JS)?;
    copy_dir(Path::new("assets/img"), &out.join("img"))?;
    println!("Selesai: {} halaman ditulis ke ./dist", pages.len());
    Ok(())
}
