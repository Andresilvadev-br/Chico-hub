//! Ícone que o próprio programa traz no executável, em PNG de 256 px.
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const SIZE: i32 = 256;

/// `None` quando o arquivo não tem ícone; nada genérico é posto no lugar.
pub fn of(path: &str) -> Option<Vec<u8>> {
    let mut file = [0u16; 260];
    let w: Vec<u16> = path.encode_utf16().collect();
    // O último elemento precisa continuar zero.
    file[..259].get_mut(..w.len())?.copy_from_slice(&w);
    let mut h = [HICON::default()];
    unsafe {
        if PrivateExtractIconsW(&file, 0, SIZE, SIZE, Some(&mut h), None, 0) != 1 || h[0].is_invalid() {
            return None;
        }
        let px = pixels(h[0]);
        let _ = DestroyIcon(h[0]);
        encode(&px?)
    }
}

unsafe fn pixels(h: HICON) -> Option<Vec<u8>> {
    unsafe {
        let mut i = ICONINFO::default();
        GetIconInfo(h, &mut i).ok()?;
        let color = bits(i.hbmColor);
        let mask = bits(i.hbmMask);
        for b in [i.hbmColor, i.hbmMask] {
            let _ = DeleteObject(b.into());
        }
        let mut px = color?;
        // Ícones antigos não têm transparência na cor; ela vem da máscara, em que preto é opaco.
        if px.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            for (p, m) in px.as_chunks_mut::<4>().0.iter_mut().zip(mask?.as_chunks::<4>().0) {
                p[3] = if m[0] == 0 { 255 } else { 0 };
            }
        }
        for p in px.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        Some(px)
    }
}

unsafe fn bits(b: HBITMAP) -> Option<Vec<u8>> {
    if b.is_invalid() {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIZE,
            biHeight: -SIZE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut px = vec![0u8; (SIZE * SIZE * 4) as usize];
    unsafe {
        let dc = GetDC(None);
        let n = GetDIBits(dc, b, 0, SIZE as u32, Some(px.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        (n == SIZE).then_some(px)
    }
}

fn encode(px: &[u8]) -> Option<Vec<u8>> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, SIZE as u32, SIZE as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().ok()?.write_image_data(px).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn extrai_o_icone_de_um_programa_real() {
        let png = super::of(r"C:\Windows\explorer.exe").expect("explorer.exe tem ícone");
        let mut r = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
        let mut px = vec![0; r.output_buffer_size().unwrap()];
        r.next_frame(&mut px).unwrap();
        let a: Vec<u8> = px.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        assert!(a.contains(&0) && a.contains(&255), "tem parte transparente e parte opaca");
        assert!(super::of(r"C:\Windows\win.ini").is_none());
        assert!(super::of(&"x".repeat(300)).is_none());
    }
}
