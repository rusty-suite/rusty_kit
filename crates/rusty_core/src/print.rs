//! Impression d'un PDF sur une imprimante du poste, **telle que le PDF est mis en page** :
//! format du papier et orientation sont lus dans le PDF (taille de sa première page) et
//! transmis à l'imprimante. Ouvrir le PDF dans le lecteur du système laissait ce lecteur
//! choisir (souvent portrait, même pour une page en paysage).
//!
//! - Windows : le PDF est rendu par Windows (`Windows.Data.Pdf`), page par page, à la
//!   résolution de l'imprimante, puis envoyé par GDI avec un `DEVMODE` (papier,
//!   orientation) ;
//! - Linux / macOS : CUPS (`lpstat`, `lp`), qui imprime le PDF tel quel sur le papier demandé.
//!
//! Utilisé par les programmes (imprimantes du poste) et par les serveurs (imprimantes du
//! serveur proposées aux programmes connectés).

use serde::{Deserialize, Serialize};

/// Une imprimante du poste.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Printer {
    pub name: String,
    /// Imprimante par défaut du système.
    pub default: bool,
}

/// Réglages d'un travail d'impression (le papier et l'orientation viennent du PDF).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintJob {
    /// Nom du document dans la file d'attente de l'imprimante.
    pub title: String,
    pub copies: u32,
    /// Windows : fichier écrit par une imprimante virtuelle (« Microsoft Print to PDF »…) au
    /// lieu de demander où l'enregistrer ; jamais reçu par le réseau.
    #[serde(skip)]
    pub output: Option<std::path::PathBuf>,
}

impl Default for PrintJob {
    fn default() -> Self {
        Self { title: "document".into(), copies: 1, output: None }
    }
}

/// Nombre de copies accepté (protège d'une valeur absurde reçue par le réseau).
pub const MAX_COPIES: u32 = 99;

/// Formats de papier reconnus : (nom CUPS, code `DMPAPER_*` de Windows, largeur et hauteur
/// en portrait, en points).
const PAPERS: [(&str, i16, f32, f32); 5] = [
    ("A4", 9, 595.28, 841.89),
    ("A5", 11, 419.53, 595.28),
    ("A3", 8, 841.89, 1190.55),
    ("Letter", 1, 612.0, 792.0),
    ("Legal", 5, 612.0, 1008.0),
];

/// Feuille d'une page : format connu (si la taille correspond, à 3 points près), taille en
/// portrait et orientation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Index dans `PAPERS`, `None` : taille libre.
    paper: Option<usize>,
    /// Largeur et hauteur en portrait (points).
    pub portrait_pt: (f32, f32),
    pub landscape: bool,
}

impl Sheet {
    /// Feuille d'une page de `w` × `h` points.
    pub fn of(w: f32, h: f32) -> Self {
        let (short, long) = if w <= h { (w, h) } else { (h, w) };
        let paper = PAPERS.iter().position(|(_, _, pw, ph)| (pw - short).abs() < 3.0 && (ph - long).abs() < 3.0);
        Sheet { paper, portrait_pt: (short, long), landscape: w > h }
    }

    /// Nom CUPS (`-o media=`) : `A4`… ou `Custom.LxHmm`.
    pub fn media(&self) -> String {
        match self.paper {
            Some(i) => PAPERS[i].0.to_string(),
            None => format!("Custom.{:.0}x{:.0}mm", pt_to_mm(self.portrait_pt.0), pt_to_mm(self.portrait_pt.1)),
        }
    }

    /// Code `DMPAPER_*` de Windows, `None` : taille libre.
    pub fn windows_paper(&self) -> Option<i16> {
        self.paper.map(|i| PAPERS[i].1)
    }
}

fn pt_to_mm(pt: f32) -> f32 {
    pt / 72.0 * 25.4
}

/// Taille de la première page d'un PDF (`/MediaBox`), en points ; `None` si introuvable.
pub fn first_page_size(pdf: &[u8]) -> Option<(f32, f32)> {
    let text = String::from_utf8_lossy(pdf);
    let at = text.find("/MediaBox")?;
    let rest = &text[at + "/MediaBox".len()..];
    let open = rest.find('[')?;
    let close = rest.find(']')?;
    let v: Vec<f32> = rest[open + 1..close].split_whitespace().filter_map(|n| n.parse().ok()).collect();
    (v.len() == 4).then(|| ((v[2] - v[0]).abs(), (v[3] - v[1]).abs()))
}

/// Imprimantes du poste (la première par défaut, si elle est connue).
pub fn printers() -> Vec<Printer> {
    let mut list = sys::printers();
    list.sort_by(|a, b| b.default.cmp(&a.default).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    list
}

/// Imprime `pdf` sur `printer`. Bloquant (plusieurs secondes) : à appeler hors du fil de
/// l'interface. L'erreur est un détail technique, à montrer sous un titre traduit.
pub fn print_pdf(printer: &str, pdf: &[u8], job: &PrintJob) -> Result<(), String> {
    if printer.trim().is_empty() {
        return Err("no printer".into());
    }
    let job = PrintJob { copies: job.copies.clamp(1, MAX_COPIES), ..job.clone() };
    log::info!("Impression de « {} » sur « {printer} » ({} copie(s))", job.title, job.copies);
    sys::print(printer, pdf, &job).inspect_err(|e| log::warn!("Impression impossible : {e}"))
}

#[cfg(windows)]
mod sys {
    use super::{PrintJob, Printer, Sheet};
    use windows::core::{HSTRING, PCWSTR, PWSTR};
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Graphics::Imaging::BitmapEncoder;
    use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Graphics::Gdi::{
        CreateDCW, DeleteDC, GetDeviceCaps, SetStretchBltMode, StretchDIBits, BITMAPINFO, DEVMODEW, DIB_RGB_COLORS, DM_COPIES, DM_ORIENTATION, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, HALFTONE, LOGPIXELSX, PHYSICALHEIGHT, PHYSICALOFFSETX, PHYSICALOFFSETY, PHYSICALWIDTH, SRCCOPY,
    };
    use windows::Win32::Graphics::Printing::{ClosePrinter, DocumentPropertiesW, EnumPrintersW, GetDefaultPrinterW, OpenPrinterW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_INFO_4W};
    use windows::Win32::Storage::Xps::{EndDoc, EndPage, StartDocW, StartPage, DOCINFOW};
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    /// `DocumentPropertiesW` : lire (`DM_OUT_BUFFER`) puis fusionner (`DM_IN_BUFFER`).
    const DM_OUT_BUFFER: u32 = 2;
    const DM_IN_BUFFER: u32 = 8;
    const DMORIENT_PORTRAIT: i16 = 1;
    const DMORIENT_LANDSCAPE: i16 = 2;
    /// Résolution de rendu maximale : au-delà, l'image est agrandie par l'imprimante (une
    /// page A3 à 600 ppp pèserait plus de 200 Mo en mémoire).
    const MAX_DPI: f32 = 300.0;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn from_wide(p: PWSTR) -> String {
        if p.is_null() {
            String::new()
        } else {
            unsafe { p.to_string().unwrap_or_default() }
        }
    }

    fn default_printer() -> String {
        let mut len = 0u32;
        unsafe {
            let _ = GetDefaultPrinterW(PWSTR::null(), &mut len);
            if len == 0 {
                return String::new();
            }
            let mut buf = vec![0u16; len as usize];
            if GetDefaultPrinterW(PWSTR(buf.as_mut_ptr()), &mut len).as_bool() {
                return String::from_utf16_lossy(&buf[..len.saturating_sub(1) as usize]);
            }
        }
        String::new()
    }

    pub fn printers() -> Vec<Printer> {
        let default = default_printer();
        let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
        let (mut needed, mut count) = (0u32, 0u32);
        unsafe {
            let _ = EnumPrintersW(flags, PCWSTR::null(), 4, None, &mut needed, &mut count);
            if needed == 0 {
                return Vec::new();
            }
            // Tampon aligné pour les structures (des pointeurs) qu'il contient.
            let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
            let bytes = std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, buf.len() * 8);
            if EnumPrintersW(flags, PCWSTR::null(), 4, Some(bytes), &mut needed, &mut count).is_err() {
                return Vec::new();
            }
            let infos = std::slice::from_raw_parts(buf.as_ptr() as *const PRINTER_INFO_4W, count as usize);
            infos
                .iter()
                .map(|i| from_wide(i.pPrinterName))
                .filter(|n| !n.is_empty())
                .map(|name| Printer { default: name == default, name })
                .collect()
        }
    }

    /// Réglages de l'imprimante (son `DEVMODE` complet, partie du pilote comprise), avec le
    /// papier et l'orientation de la feuille.
    fn devmode(printer: &str, sheet: &Sheet) -> Result<Vec<u64>, String> {
        let name = wide(printer);
        let mut h = HANDLE::default();
        unsafe {
            OpenPrinterW(PCWSTR(name.as_ptr()), &mut h, None).map_err(|e| format!("OpenPrinter: {e}"))?;
            let size = DocumentPropertiesW(None, h, PCWSTR(name.as_ptr()), None, None, 0);
            if size <= 0 {
                let _ = ClosePrinter(h);
                return Err("DocumentProperties".into());
            }
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let dm = buf.as_mut_ptr() as *mut DEVMODEW;
            DocumentPropertiesW(None, h, PCWSTR(name.as_ptr()), Some(dm), None, DM_OUT_BUFFER);
            let d = &mut *dm;
            d.Anonymous1.Anonymous1.dmOrientation = if sheet.landscape { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT };
            d.dmFields |= DM_ORIENTATION;
            match sheet.windows_paper() {
                Some(code) => {
                    d.Anonymous1.Anonymous1.dmPaperSize = code;
                    d.dmFields |= DM_PAPERSIZE;
                }
                None => {
                    // Taille libre, en dixièmes de millimètre (portrait).
                    d.Anonymous1.Anonymous1.dmPaperSize = 0;
                    d.Anonymous1.Anonymous1.dmPaperWidth = (super::pt_to_mm(sheet.portrait_pt.0) * 10.0) as i16;
                    d.Anonymous1.Anonymous1.dmPaperLength = (super::pt_to_mm(sheet.portrait_pt.1) * 10.0) as i16;
                    d.dmFields |= DM_PAPERWIDTH | DM_PAPERLENGTH;
                }
            }
            // Les copies sont envoyées une à une (certains pilotes ignorent `dmCopies`).
            d.Anonymous1.Anonymous1.dmCopies = 1;
            d.dmFields |= DM_COPIES;
            // Le pilote valide et complète les réglages (sa partie privée comprise).
            DocumentPropertiesW(None, h, PCWSTR(name.as_ptr()), Some(dm), Some(dm), DM_IN_BUFFER | DM_OUT_BUFFER);
            let _ = ClosePrinter(h);
            Ok(buf)
        }
    }

    /// Le PDF chargé par Windows depuis la mémoire.
    fn load(pdf: &[u8]) -> windows::core::Result<PdfDocument> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(pdf)?;
        writer.StoreAsync()?.get()?;
        writer.FlushAsync()?.get()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        PdfDocument::LoadFromStreamAsync(&stream)?.get()
    }

    /// Image BMP d'une page, à `w` × `h` pixels.
    fn render(doc: &PdfDocument, index: u32, w: u32, h: u32) -> windows::core::Result<Vec<u8>> {
        let page = doc.GetPage(index)?;
        let opts = PdfPageRenderOptions::new()?;
        opts.SetDestinationWidth(w)?;
        opts.SetDestinationHeight(h)?;
        opts.SetBitmapEncoderId(BitmapEncoder::BmpEncoderId()?)?;
        let stream = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&stream, &opts)?.get()?;
        let size = stream.Size()? as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(size)?.get()?;
        let mut bytes = vec![0u8; size as usize];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    }

    pub fn print(printer: &str, pdf: &[u8], job: &PrintJob) -> Result<(), String> {
        // WinRT dans ce fil (déjà initialisé : l'erreur est sans importance).
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        let doc = load(pdf).map_err(|e| format!("PDF: {e}"))?;
        let pages = doc.PageCount().map_err(|e| e.to_string())?;
        if pages == 0 {
            return Err("empty PDF".into());
        }
        // Taille de la première page (en 1/96 de pouce) : papier et orientation du travail.
        let first = doc.GetPage(0).and_then(|p| p.Size()).map_err(|e| e.to_string())?;
        let sheet = Sheet::of(first.Width * 0.75, first.Height * 0.75);
        let dm = devmode(printer, &sheet)?;
        let name = wide(printer);
        let driver = wide("WINSPOOL");
        unsafe {
            let dc = CreateDCW(PCWSTR(driver.as_ptr()), PCWSTR(name.as_ptr()), PCWSTR::null(), Some(dm.as_ptr() as *const DEVMODEW));
            if dc.is_invalid() {
                return Err("CreateDC".into());
            }
            // Feuille entière (marges physiques comprises) : la mise en page du PDF est gardée.
            let (pw, ph) = (GetDeviceCaps(dc, PHYSICALWIDTH), GetDeviceCaps(dc, PHYSICALHEIGHT));
            let (ox, oy) = (GetDeviceCaps(dc, PHYSICALOFFSETX), GetDeviceCaps(dc, PHYSICALOFFSETY));
            let dpi = GetDeviceCaps(dc, LOGPIXELSX).max(72) as f32;
            let factor = (MAX_DPI / dpi).min(1.0);
            let title = HSTRING::from(job.title.as_str());
            let output = job.output.as_ref().map(|p| HSTRING::from(p.as_os_str()));
            let info = DOCINFOW {
                cbSize: std::mem::size_of::<DOCINFOW>() as i32,
                lpszDocName: PCWSTR(title.as_ptr()),
                lpszOutput: output.as_ref().map_or(PCWSTR::null(), |o| PCWSTR(o.as_ptr())),
                ..Default::default()
            };
            let result = (|| -> Result<(), String> {
                if StartDocW(dc, &info) <= 0 {
                    return Err("StartDoc".into());
                }
                for _ in 0..job.copies {
                    for i in 0..pages {
                        let (w, h) = (((pw as f32) * factor) as u32, ((ph as f32) * factor) as u32);
                        let bmp = render(&doc, i, w.max(1), h.max(1)).map_err(|e| format!("page {}: {e}", i + 1))?;
                        // BMP : en-tête de fichier (14 octets), puis BITMAPINFO, puis les pixels.
                        let le = |at: usize| i32::from_le_bytes([bmp[at], bmp[at + 1], bmp[at + 2], bmp[at + 3]]);
                        let offset = if bmp.len() >= 54 { le(10) as usize } else { 0 };
                        if offset < 54 || offset > bmp.len() {
                            return Err("bitmap".into());
                        }
                        // En-tête recopié dans un tampon aligné (dans le fichier, il commence à
                        // l'octet 14 : pas aligné pour la structure).
                        let mut header = vec![0u32; (offset - 14).div_ceil(4)];
                        std::ptr::copy_nonoverlapping(bmp[14..offset].as_ptr(), header.as_mut_ptr() as *mut u8, offset - 14);
                        let bmi = header.as_ptr() as *const BITMAPINFO;
                        let (bw, bh) = (le(18), le(22).abs());
                        if StartPage(dc) <= 0 {
                            return Err("StartPage".into());
                        }
                        SetStretchBltMode(dc, HALFTONE);
                        StretchDIBits(dc, -ox, -oy, pw, ph, 0, 0, bw, bh, Some(bmp[offset..].as_ptr() as *const _), bmi, DIB_RGB_COLORS, SRCCOPY);
                        if EndPage(dc) <= 0 {
                            return Err("EndPage".into());
                        }
                    }
                }
                if EndDoc(dc) <= 0 {
                    return Err("EndDoc".into());
                }
                Ok(())
            })();
            let _ = DeleteDC(dc);
            result
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use super::{PrintJob, Printer, Sheet};
    use std::process::Command;

    pub fn printers() -> Vec<Printer> {
        let default = Command::new("lpstat").arg("-d").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        // « system default destination: NOM »
        let default = default.rsplit(':').next().unwrap_or("").trim().to_string();
        let Ok(out) = Command::new("lpstat").arg("-e").output() else { return Vec::new() };
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(|n| Printer { name: n.to_string(), default: n == default })
            .collect()
    }

    pub fn print(printer: &str, pdf: &[u8], job: &PrintJob) -> Result<(), String> {
        let dir = std::env::temp_dir().join("rusty_print");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join(format!("{}-{}.pdf", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
        std::fs::write(&file, pdf).map_err(|e| e.to_string())?;
        let mut cmd = Command::new("lp");
        cmd.args(["-d", printer, "-n", &job.copies.to_string(), "-t", &job.title]);
        // Papier de la page ; CUPS tourne lui-même une page en paysage sur la feuille.
        if let Some((w, h)) = super::first_page_size(pdf) {
            cmd.args(["-o", &format!("media={}", Sheet::of(w, h).media())]);
        }
        let out = cmd.arg(&file).output();
        let _ = std::fs::remove_file(&file);
        let out = out.map_err(|e| format!("lp: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_keeps_paper_and_orientation() {
        let a4 = Sheet::of(841.89, 595.28);
        assert!(a4.landscape);
        assert_eq!((a4.media(), a4.windows_paper()), ("A4".to_string(), Some(9)));
        let letter = Sheet::of(612.0, 792.0);
        assert!(!letter.landscape);
        assert_eq!(letter.windows_paper(), Some(1));
        let free = Sheet::of(283.46, 425.2);
        assert_eq!((free.media(), free.windows_paper()), ("Custom.100x150mm".to_string(), None));
    }

    #[test]
    fn reads_the_first_page_size() {
        let pdf = b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 841.89 595.28] >> endobj\n2 0 obj << /MediaBox [0 0 10 10] >> endobj";
        assert_eq!(first_page_size(pdf), Some((841.89, 595.28)));
        assert_eq!(first_page_size(b"rien"), None);
    }

    /// Vraie impression (Windows) : un PDF en paysage imprimé par « Microsoft Print to PDF »
    /// reste en paysage. `cargo test -p rusty_core print -- --ignored`.
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn landscape_pdf_is_printed_in_landscape() {
        let printer = "Microsoft Print to PDF";
        assert!(printers().iter().any(|p| p.name == printer), "imprimante virtuelle absente");
        let pdf = std::fs::read(std::env::var("RUSTY_PRINT_SAMPLE").expect("RUSTY_PRINT_SAMPLE : un PDF en paysage")).unwrap();
        let out = std::env::temp_dir().join("rusty_print_test.pdf");
        let _ = std::fs::remove_file(&out);
        print_pdf(printer, &pdf, &PrintJob { title: "test".into(), copies: 1, output: Some(out.clone()) }).unwrap();
        // L'imprimante écrit le fichier en arrière-plan.
        for _ in 0..60 {
            if std::fs::metadata(&out).is_ok_and(|m| m.len() > 0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        let printed = std::fs::read(&out).unwrap();
        let (w, h) = first_page_size(&printed).expect("MediaBox");
        assert!(w > h, "imprimé en portrait : {w} x {h}");
    }

    #[test]
    fn empty_printer_is_refused() {
        assert!(print_pdf(" ", b"", &PrintJob::default()).is_err());
    }
}
