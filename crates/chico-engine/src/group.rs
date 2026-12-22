//! Transforma os nós soltos do Windows em aparelhos. Função pura: a mesma entrada dá a mesma lista.
use chico_core::catalog::{Catalog, DeviceEntry, Protocol, level};
use chico_core::model::*;
use chico_core::tr;
use chico_platform::{Node, edid};
use std::collections::{BTreeMap, HashMap};

/// Contêiner do próprio computador: teclado de notebook, placa de som integrada, controladoras.
const PC: &str = "00000000-0000-0000-ffff-ffffffffffff";

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub device: Device,
    pub protocol: Option<Protocol>,
    pub windows_battery: Option<u8>,
    /// Parece peça do próprio computador (teclado e câmera do notebook): só entra se a pessoa pedir.
    pub internal: bool,
}

/// `\\?\HID#VID_046D&PID_C547&MI_00#8&1#{guid}` → `HID\VID_046D&PID_C547&MI_00\8&1`
pub fn instance(path: &str) -> Option<String> {
    let mut p = path.trim_start_matches(r"\\?\").split('#');
    Some(format!(r"{}\{}\{}", p.next()?, p.next()?, p.next()?).to_uppercase())
}

/// Aceita as formas USB (`VID_046D&PID_C547`) e Bluetooth (`VID&02046D_PID&B023`).
pub fn vid_pid(id: &str) -> Option<(u16, u16)> {
    let up = id.to_uppercase();
    let take = |key: &str| {
        let rest = &up[up.find(key)? + key.len()..];
        let h: String = rest.trim_start_matches(['_', '&']).chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        u16::from_str_radix(h.get(h.len().checked_sub(4)?..)?, 16).ok()
    };
    Some((take("VID")?, take("PID")?))
}

fn generic(name: &str) -> bool {
    let n = name.to_lowercase();
    n.trim().len() < 3
        || [
            "composite", "composto", "input device", "dispositivo de entrada", "hid-compliant", "compatível com hid", "em conformidade com hid",
            "generic", "genérico", "usb device", "dispositivo usb", "bluetooth le", "usb receiver", "2.4g receiver", "wireless receiver", "usb audio device",
        ]
        .iter()
        .any(|g| n.contains(g))
}

fn kind_from_name(n: &str) -> Option<DeviceKind> {
    let n = n.to_lowercase();
    let has = |l: &[&str]| l.iter().any(|w| n.contains(w));
    Some(if has(&["mousepad", "mouse pad", "firefly"]) {
        DeviceKind::Mousepad
    } else if has(&["headset", "headphone", "earbuds", "buds", "airpods"]) {
        DeviceKind::Headset
    } else if has(&["microphone", "microfone", "solocast", "quadcast", "yeti"]) {
        DeviceKind::Microphone
    } else if has(&["webcam", "camera", "câmera"]) {
        DeviceKind::Webcam
    } else if has(&["gamepad", "controller", "xbox", "dualsense", "dualshock", "joystick"]) {
        DeviceKind::Controller
    } else if has(&["keyboard", "teclado"]) {
        DeviceKind::Keyboard
    } else if has(&["mouse", "trackball"]) {
        DeviceKind::Mouse
    } else {
        return None;
    })
}

fn is(n: &Node, class: &str) -> bool {
    n.class.eq_ignore_ascii_case(class)
}

pub fn group(nodes: &[Node], ifaces: &[HidIface], cat: &Catalog) -> Vec<Found> {
    let by_id: HashMap<String, &Node> = nodes.iter().map(|n| (n.id.to_uppercase(), n)).collect();
    let root = |n: &Node| -> Option<(String, bool)> {
        if let Some(c) = n.container.as_ref().filter(|c| *c != PC) {
            return Some((c.clone(), false));
        }
        // Drivers antigos não informam contêiner, e notebooks marcam entradas USB como parte do computador,
        // junto com o mouse ligado nelas: vale o aparelho USB de onde o nó descende.
        let pc = n.container.is_some();
        let mut at = n;
        for _ in 0..8 {
            if at.id.to_uppercase().starts_with(r"USB\VID_") && !at.id.to_uppercase().contains("&MI_") {
                return Some((at.id.to_uppercase(), pc));
            }
            at = by_id.get(&at.parent.as_ref()?.to_uppercase())?;
        }
        None
    };

    // Um contêiner pode reunir produtos distintos (teclado com hub e receptor embutidos).
    let mut boxes: BTreeMap<(String, bool), Vec<&Node>> = BTreeMap::new();
    for n in nodes {
        if let Some(r) = root(n) {
            boxes.entry(r).or_default().push(n);
        } else if is(n, "Monitor") {
            boxes.entry((n.id.to_uppercase(), false)).or_default().push(n);
        }
    }
    let mut out = vec![];
    for ((key, pc), ns) in boxes {
        let place = |f: Option<Found>| f.map(|f| Found { internal: pc && !external(&f.device, cat), ..f });
        let hid: Vec<&HidIface> = ifaces.iter().filter(|i| instance(&i.path).is_some_and(|id| ns.iter().any(|n| n.id.eq_ignore_ascii_case(&id)))).collect();
        let mut ids: Vec<(u16, u16)> = hid.iter().map(|i| (i.vid, i.pid)).collect();
        for n in &ns {
            if ["MEDIA", "Camera", "Image", "XnaComposite", "XboxComposite"].iter().any(|c| is(n, c)) {
                ids.extend(vid_pid(&n.id));
            }
        }
        ids.sort_unstable();
        ids.dedup();
        if ids.len() <= 1 {
            let id = ids.first().copied().or_else(|| ns.iter().find_map(|n| vid_pid(&n.id)));
            out.extend(place(build(&key, id, &ns, &hid, cat)));
            continue;
        }
        let sound = ids.iter().copied().find(|i| ns.iter().any(|n| is(n, "MEDIA") && vid_pid(&n.id) == Some(*i))).unwrap_or(ids[0]);
        for id in ids {
            let ns: Vec<&Node> = ns.iter().copied().filter(|n| vid_pid(&n.id).unwrap_or(sound) == id).collect();
            let hid: Vec<&HidIface> = hid.iter().copied().filter(|i| (i.vid, i.pid) == id).collect();
            out.extend(place(build(&key, Some(id), &ns, &hid, cat)));
        }
    }
    out.sort_by_key(|f| (rank(f.device.kind), f.device.vendor.to_lowercase(), f.device.model.to_lowercase(), f.device.id.clone()));
    out
}

/// Ligado numa entrada marcada como interna, mas certamente não é peça do computador: está no catálogo ou é
/// um mouse. Touchpads também se anunciam como mouse, só que junto de uma superfície de toque (página 0x0D).
fn external(d: &Device, cat: &Catalog) -> bool {
    d.vid.zip(d.pid).is_some_and(|(v, p)| !cat.lookup(v, p).is_empty()) || (d.kind == DeviceKind::Mouse && !d.interfaces.iter().any(|i| i.usage_page == 0x0D))
}

pub fn rank(k: DeviceKind) -> usize {
    use DeviceKind::*;
    [Mouse, Keyboard, Headset, Headphones, Microphone, AudioInterface, Webcam, Controller, Monitor, Mousepad, Receiver, Other]
        .iter()
        .position(|x| *x == k)
        .unwrap_or(99)
}

fn build(key: &str, id: Option<(u16, u16)>, ns: &[&Node], hid: &[&HidIface], cat: &Catalog) -> Option<Found> {
    if let Some(m) = ns.iter().find(|n| is(n, "Monitor")) {
        return Some(monitor(m));
    }
    let bt = ns.iter().any(|n| n.id.to_uppercase().starts_with("BTH"));
    let entries: Vec<&DeviceEntry> = id.map(|(v, p)| cat.lookup(v, p)).unwrap_or_default();

    // Nome: o que o aparelho grava no descritor vale mais que o texto do driver.
    let top = |n: &&&Node| {
        let up = n.id.to_uppercase();
        (up.starts_with("USB\\") && !up.contains("&MI_")) || up.starts_with(r"BTHENUM\DEV_") || up.starts_with(r"BTHLE\DEV_")
    };
    let main = ns.iter().find(top).or(ns.first())?;
    let named = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !generic(s)).map(str::to_string);
    let product = named(&main.bus_name)
        .or_else(|| hid.iter().find_map(|i| named(&i.product)))
        .or_else(|| bt.then(|| named(&main.name)).flatten())
        .or_else(|| ns.iter().filter(|n| is(n, "MEDIA") || is(n, "Camera")).find_map(|n| named(&n.bus_name).or_else(|| named(&n.name))));

    let entry = match entries[..] {
        [e] => Some(e),
        // VID/PID repetido entre modelos: o nome do descritor pode desempatar.
        _ => product.as_ref().and_then(|p| {
            let p = p.to_lowercase();
            let mut hit = entries.iter().filter(|e| p.contains(&e.name.to_lowercase()));
            hit.next().filter(|_| hit.next().is_none()).copied()
        }),
    };
    let candidates: Vec<String> = if entry.is_none() { entries.iter().map(|e| e.name.clone()).collect() } else { vec![] };

    let render = ns.iter().any(|n| is(n, "AudioEndpoint") && n.id.contains("{0.0.0."));
    let capture = ns.iter().any(|n| is(n, "AudioEndpoint") && n.id.contains("{0.0.1."));
    let usage = |u: u16| hid.iter().filter(|i| i.usage_page == 1 && i.usage == u).map(|i| i.interface).min();
    // Sem leitura HID, a classe que o Windows deu a cada parte diz o mesmo.
    let part = |n: &Node| n.id.to_uppercase().split_once("&MI_").and_then(|(_, r)| i32::from_str_radix(r.get(..2)?, 16).ok()).unwrap_or(0);
    let role = |u: u16, c: &str| usage(u).or_else(|| ns.iter().filter(|n| hid.is_empty() && is(n, c)).map(|n| part(n)).min());
    // Mouse sozinho na própria interface: é o mouse de verdade. Em teclados ele divide a interface com outras coleções.
    let own_mouse = hid.iter().any(|i| i.usage_page == 1 && i.usage == 2 && !i.path.to_uppercase().contains("&COL"));
    let kind = entry
        .map(|e| e.kind)
        .filter(|k| *k != DeviceKind::Other)
        .or_else(|| {
            // Todos os modelos possíveis são do mesmo tipo.
            let k = entries.first()?.kind;
            entries.iter().all(|e| e.kind == k).then_some(k)
        })
        .or_else(|| product.as_deref().and_then(kind_from_name))
        .or_else(|| hid.iter().any(|i| chico_protocols::delux::is_event(i)).then_some(DeviceKind::Mouse))
        .or_else(|| {
            Some(if ns.iter().any(|n| is(n, "Camera") || is(n, "Image")) {
                DeviceKind::Webcam
            } else if ns.iter().any(|n| is(n, "XnaComposite") || is(n, "XboxComposite") || n.id.to_uppercase().contains("&IG_"))
                || usage(5).or(usage(4)).is_some()
            {
                DeviceKind::Controller
            } else if render && capture {
                DeviceKind::Headset
            } else if render {
                DeviceKind::Headphones
            } else if capture {
                DeviceKind::Microphone
            } else {
                // Mouses anunciam teclado (macros) e vice-versa: a primeira interface diz o que ele é.
                match (role(2, "Mouse"), role(6, "Keyboard")) {
                    (Some(m), Some(k)) if k < m && !(own_mouse && product.is_none()) => DeviceKind::Keyboard,
                    (Some(_), _) => DeviceKind::Mouse,
                    (None, Some(_)) => DeviceKind::Keyboard,
                    _ => return None,
                }
            })
        });
    // Sem função conhecida (hub, pendrive, controladora de LED da placa-mãe): não é periférico nosso.
    let kind = kind?;
    if entries.is_empty() && hid.is_empty() && !render && !capture && !matches!(kind, DeviceKind::Webcam | DeviceKind::Controller | DeviceKind::Mouse | DeviceKind::Keyboard) {
        return None;
    }

    let maker = hid.iter().find_map(|i| i.manufacturer.clone()).or_else(|| main.manufacturer.clone()).filter(|m| !m.starts_with('(') && !generic(m));
    let brand = entry
        .and_then(|e| cat.vendor(&e.vendor))
        .or_else(|| {
            let v = entries.first()?;
            entries.iter().all(|e| e.vendor == v.vendor).then(|| cat.vendor(&v.vendor)).flatten()
        })
        .or_else(|| id.and_then(|(v, _)| cat.vendor_by_vid(v)))
        .or_else(|| product.as_deref().and_then(|p| cat.vendor_by_name(p)))
        .or_else(|| maker.as_deref().and_then(|p| cat.vendor_by_name(p)));
    let vendor = brand.map(|b| b.name.clone()).or(maker).unwrap_or_else(|| tr("Fabricante não informado").into());

    let model = entry.map(|e| e.name.clone()).or(product.map(|p| strip(&p, &vendor))).unwrap_or_else(|| {
        match kind {
            DeviceKind::Mouse => tr("Mouse sem nome"),
            DeviceKind::Keyboard => tr("Teclado sem nome"),
            DeviceKind::Headset | DeviceKind::Headphones => tr("Headset sem nome"),
            DeviceKind::Microphone => tr("Microfone sem nome"),
            DeviceKind::Webcam => tr("Webcam sem nome"),
            DeviceKind::Controller => tr("Controle sem nome"),
            _ => tr("Aparelho sem nome"),
        }
        .into()
    });
    let identification = match (&entry, candidates.len()) {
        (Some(_), _) => Identification::Catalog,
        (None, 0) => Identification::System,
        _ => Identification::Ambiguous,
    };

    let owned: Vec<HidIface> = hid.iter().map(|i| (*i).clone()).collect();
    let protocol = entry
        .and_then(|e| e.protocol.clone())
        .or_else(|| {
            // Modelos diferentes que falam exatamente o mesmo protocolo não precisam de desempate.
            let p = entries.first()?.protocol.clone()?;
            entries.iter().all(|e| e.protocol.as_ref().is_some_and(|q| q.family == p.family && q.params == p.params)).then_some(p)
        })
        .or_else(|| id.and_then(|(v, _)| chico_protocols::autodetect(v, &owned)))
        .filter(|_| !owned.is_empty());

    let low = model.to_lowercase();
    let connection = if bt {
        Connection::Bluetooth
    } else if let Some(c) = entry.and_then(|e| e.connection) {
        c
    } else if ["wireless", "sem fio", "2.4g", "dongle", "receiver"].iter().any(|w| low.contains(w)) || kind == DeviceKind::Receiver {
        Connection::Wireless
    } else {
        Connection::Usb
    };
    let mut software: Vec<String> = entry.map(|e| e.software.clone()).unwrap_or_default();
    for s in brand.iter().flat_map(|b| &b.software) {
        if !software.contains(s) {
            software.push(s.clone());
        }
    }
    let note = entry.and_then(|e| e.note.clone()).or_else(|| {
        (protocol.is_none()).then(|| {
            if brand.is_some() {
                tr("Aparelho reconhecido. O fabricante não publica o protocolo deste modelo, então os ajustes ficam no software oficial.").into()
            } else {
                tr("O Windows reconhece este aparelho, mas ele não está no catálogo. O CHICO HUB não envia comandos a aparelhos que não conhece.").into()
            }
        })
    });
    // O driver do fabricante diz mais que o genérico do Windows.
    let foreign = |n: &&&Node| n.driver.provider.as_deref().is_some_and(|p| !p.to_lowercase().contains("microsoft"));
    let mut driver = ns.iter().find(foreign).unwrap_or(main).driver.clone();
    driver.problem = ns.iter().map(|n| n.driver.problem).find(|p| *p != 0).unwrap_or(0);

    let serial = hid.iter().find_map(|i| i.serial.clone()).filter(|s| s.len() > 3 && s.chars().any(|c| c != '0'));
    let known = brand.is_some();
    Some(Found {
        internal: false,
        windows_battery: ns.iter().find_map(|n| n.battery),
        device: Device {
            id: match id {
                Some((v, p)) => format!("c:{key}:{v:04x}:{p:04x}"),
                None => format!("c:{key}"),
            },
            kind,
            vendor,
            model,
            identification,
            candidates,
            vid: id.map(|i| i.0),
            pid: id.map(|i| i.1),
            serial,
            hardware_rev: hid.first().map(|i| format!("{:x}.{:02x}", i.release >> 8, i.release & 0xFF)),
            driver,
            connection,
            connected: ns.iter().find_map(|n| n.bt_connected).unwrap_or(true),
            protocol: protocol.as_ref().map(|p| p.family.clone()),
            level: level(entry.or(entries.first().copied()), false, known),
            software,
            interfaces: owned,
            instance_ids: ns.iter().map(|n| n.id.clone()).collect(),
            links: ns.iter().filter(|n| is(n, "AudioEndpoint")).filter_map(|n| n.id.rsplit('\\').next()).map(|s| s.to_lowercase()).collect(),
            note,
            ..Default::default()
        },
        protocol,
    })
}

fn monitor(n: &Node) -> Found {
    let code = n.id.split('\\').nth(1).unwrap_or("");
    let vendor = edid::vendor(code).unwrap_or(tr("Fabricante não informado"));
    let model = n.bus_name.clone().or_else(|| n.name.clone()).unwrap_or_else(|| code.into());
    Found {
        internal: false,
        protocol: None,
        windows_battery: None,
        device: Device {
            id: format!("m:{}", n.id.to_lowercase()),
            kind: DeviceKind::Monitor,
            model: strip(&model, vendor),
            vendor: vendor.into(),
            identification: Identification::System,
            connection: if n.container.as_deref() == Some(PC) { Connection::Internal } else { Connection::Display },
            connected: true,
            driver: n.driver.clone(),
            level: CompatLevel::Blue,
            instance_ids: vec![n.id.clone()],
            ..Default::default()
        },
    }
}

/// "Logitech G502 HERO Gaming Mouse" de Logitech → "G502 HERO Gaming Mouse"
pub fn strip(name: &str, vendor: &str) -> String {
    let n = name.trim();
    match n.get(..vendor.len()) {
        Some(p) if p.eq_ignore_ascii_case(vendor) && n.len() > vendor.len() + 1 => n[vendor.len()..].trim().to_string(),
        _ => n.to_string(),
    }
}

/// Tudo o que o Windows enxerga no USB e no Bluetooth, inclusive o que não é periférico. Sem número de série.
pub fn seen(nodes: &[Node], ifaces: &[HidIface]) -> Vec<Seen> {
    let up: Vec<String> = nodes.iter().map(|n| n.id.to_uppercase()).collect();
    let at: HashMap<&str, usize> = up.iter().enumerate().map(|(i, u)| (u.as_str(), i)).collect();
    let top = |u: &str| (u.starts_with(r"USB\VID_") && !u.contains("&MI_")) || u.starts_with(r"BTHENUM\DEV_") || u.starts_with(r"BTHLE\DEV_");
    let mut parts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..nodes.len() {
        let mut k = i;
        for _ in 0..8 {
            if top(&up[k]) {
                parts.entry(k).or_default().push(i);
                break;
            }
            let Some(p) = nodes[k].parent.as_ref().and_then(|p| at.get(p.to_uppercase().as_str())) else { break };
            k = *p;
        }
    }
    parts
        .into_iter()
        .map(|(k, all)| {
            let n = &nodes[k];
            let mut hid: Vec<String> =
                ifaces.iter().filter(|i| instance(&i.path).is_some_and(|id| all.iter().any(|x| up[*x] == id))).map(|i| format!("{:04X}/{:04X}", i.usage_page, i.usage)).collect();
            hid.sort();
            hid.dedup();
            let mut classes: Vec<String> = all.iter().map(|x| nodes[*x].class.clone()).filter(|c| !c.is_empty()).collect();
            classes.sort();
            classes.dedup();
            Seen {
                instance: n.id.clone(),
                name: n.bus_name.clone().or_else(|| n.name.clone()).unwrap_or_default(),
                usb: all.iter().find_map(|x| vid_pid(&nodes[*x].id)).map(|(v, p)| format!("{v:04X}:{p:04X}")),
                bluetooth: up[k].starts_with("BTH"),
                internal: n.container.as_deref() == Some(PC),
                problem: n.driver.problem,
                classes,
                hid,
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub instance: String,
    pub name: String,
    pub usb: Option<String>,
    pub bluetooth: bool,
    pub internal: bool,
    pub problem: u32,
    pub classes: Vec<String>,
    pub hid: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, class: &str, container: &str, name: &str) -> Node {
        Node { id: id.into(), class: class.into(), container: Some(container.into()), bus_name: Some(name.into()), ..Default::default() }
    }
    fn iface(id: &str, page: u16, usage: u16, n: i32) -> HidIface {
        let (vid, pid) = vid_pid(id).unwrap();
        HidIface {
            path: format!(r"\\?\{}#{{4d1e55b2-f16f-11cf-88cb-001111000030}}", id.replace('\\', "#").to_lowercase()),
            vid,
            pid,
            usage_page: page,
            usage,
            interface: n,
            ..Default::default()
        }
    }
    fn run(n: &[Node], i: &[HidIface]) -> Vec<Found> {
        group(n, i, &Catalog::embedded())
    }

    #[test]
    fn parses_usb_and_bluetooth_ids() {
        assert_eq!(vid_pid(r"HID\VID_046D&PID_C547&MI_00\8&1"), Some((0x046D, 0xC547)));
        assert_eq!(vid_pid(r"BTHENUM\{00001124-0000-1000-8000-00805f9b34fb}_VID&0002046d_PID&b023\7&1"), Some((0x046D, 0xB023)));
        assert_eq!(vid_pid(r"HID\{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&02046d_PID&b035&Col01\8&1"), Some((0x046D, 0xB035)));
        assert_eq!(vid_pid(r"SWD\MMDEVAPI\{0.0.0.00000000}.{abc}"), None);
    }

    #[test]
    fn interfaces_of_one_mouse_are_one_device() {
        let n = [
            node(r"USB\VID_046D&PID_C09B\1234", "USB", "aaa", "PRO X SUPERLIGHT 2"),
            node(r"HID\VID_046D&PID_C09B&MI_00\7&A", "Mouse", "aaa", ""),
            node(r"HID\VID_046D&PID_C09B&MI_01&COL01\7&B", "Keyboard", "aaa", ""),
            node(r"HID\VID_046D&PID_C09B&MI_02&COL02\7&C", "HIDClass", "aaa", ""),
        ];
        let i = [iface(&n[1].id, 1, 2, 0), iface(&n[2].id, 1, 6, 1), iface(&n[3].id, 0xFF00, 2, 2)];
        let r = run(&n, &i);
        assert_eq!(r.len(), 1);
        let d = &r[0].device;
        assert_eq!((d.kind, d.vendor.as_str(), d.model.as_str()), (DeviceKind::Mouse, "Logitech", "PRO X SUPERLIGHT 2"));
        assert_eq!(d.identification, Identification::Catalog);
        assert_eq!(d.interfaces.len(), 3);
        assert_eq!(r[0].protocol.as_ref().unwrap().family, "hidpp");
    }

    #[test]
    fn unknown_keyboard_with_mouse_collection_is_a_keyboard() {
        let n = [node(r"USB\VID_258A&PID_FFF1\5&1", "USB", "k", "Gaming Keyboard X"), node(r"HID\VID_258A&PID_FFF1&MI_00\7&A", "Keyboard", "k", ""), node(r"HID\VID_258A&PID_FFF1&MI_01&COL01\7&B", "Mouse", "k", "")];
        let i = [iface(&n[1].id, 1, 6, 0), iface(&n[2].id, 1, 2, 1)];
        let r = run(&n, &i);
        assert_eq!(r[0].device.kind, DeviceKind::Keyboard);
        assert_eq!(r[0].device.model, "Gaming Keyboard X");
        assert!(r[0].protocol.is_none(), "nunca enviar comandos a um aparelho desconhecido");
        assert_eq!(r[0].device.level, CompatLevel::Gray);
    }

    #[test]
    fn internal_parts_and_led_controllers_are_not_peripherals() {
        let n = [
            node(r"HID\VID_06CB&PID_CE67\5&1", "Mouse", PC, "touchpad"),
            node(r"SWD\MMDEVAPI\{0.0.0.00000000}.{x}", "AudioEndpoint", PC, ""),
            node(r"USB\VID_048D&PID_5702\5&2", "USB", "led", "ITE Device"),
            node(r"HID\VID_048D&PID_5702\6&2", "HIDClass", "led", ""),
            node(r"USB\VID_0781&PID_5581\5&3", "USB", "pen", "Ultra"),
        ];
        assert_eq!(run(&n, &[iface(&n[0].id, 1, 2, 0), iface(&n[3].id, 0xFF89, 0xCC, 0)]), vec![]);
    }

    /// Notebooks marcam entradas USB como parte do computador; o mouse ligado nelas sumia da lista.
    #[test]
    fn mouse_in_a_port_marked_internal_still_shows() {
        let usb = |id: &str, name: &str| node(id, "USB", PC, name);
        let part = |id: &str, class: &str, up: &str| Node { parent: Some(up.into()), ..node(id, class, PC, "") };
        let (a, b, c, d) = (r"USB\VID_1D57&PID_FA60\1", r"USB\VID_9999&PID_0001\1", r"USB\VID_8888&PID_0002\1", r"USB\VID_7777&PID_0003\1");
        let n = [
            usb(a, "2.4G Wireless Receiver"),
            part(r"HID\VID_1D57&PID_FA60&MI_00\7&A", "Keyboard", a),
            part(r"HID\VID_1D57&PID_FA60&MI_01\7&B", "Mouse", a),
            usb(b, "Mouse qualquer"),
            part(r"HID\VID_9999&PID_0001\7&C", "Mouse", b),
            usb(c, "Teclado do notebook"),
            part(r"HID\VID_8888&PID_0002&MI_00\7&D", "Keyboard", c),
            usb(d, "Touch"),
            part(r"HID\VID_7777&PID_0003&COL01\7&E", "Mouse", d),
            part(r"HID\VID_7777&PID_0003&COL02\7&F", "HIDClass", d),
        ];
        let i = [iface(&n[1].id, 1, 6, 0), iface(&n[2].id, 1, 2, 1), iface(&n[4].id, 1, 2, 0), iface(&n[6].id, 1, 6, 0), iface(&n[8].id, 1, 2, 0), iface(&n[9].id, 0x0D, 5, 0)];
        let mut r: Vec<_> = run(&n, &i).iter().map(|f| (f.device.vid.unwrap(), f.device.kind, f.internal)).collect();
        r.sort_by_key(|x| x.0);
        assert_eq!(r, [(0x1D57, DeviceKind::Mouse, false), (0x7777, DeviceKind::Mouse, true), (0x8888, DeviceKind::Keyboard, true), (0x9999, DeviceKind::Mouse, false)]);
        let s = seen(&n, &i);
        assert_eq!((s.len(), s[0].usb.as_deref(), s[0].internal), (4, Some("1D57:FA60"), true));
        assert_eq!(s[0].hid, ["0001/0002", "0001/0006"]);
    }

    #[test]
    fn unnamed_dongle_with_its_own_mouse_interface_is_a_mouse() {
        let n = [node(r"USB\VID_9999&PID_0001\1", "USB", "k", "2.4G Receiver"), node(r"HID\VID_9999&PID_0001&MI_00\7&A", "Keyboard", "k", ""), node(r"HID\VID_9999&PID_0001&MI_01\7&B", "Mouse", "k", "")];
        assert_eq!(run(&n, &[iface(&n[1].id, 1, 6, 0), iface(&n[2].id, 1, 2, 1)])[0].device.kind, DeviceKind::Mouse);
        // Sem nenhuma leitura HID, a classe do Windows basta para ele aparecer.
        assert_eq!(run(&n[2..], &[])[0].device.kind, DeviceKind::Mouse);
    }

    #[test]
    fn headset_links_its_audio_endpoints() {
        let n = [
            node(r"USB\VID_1234&PID_0001\5&1", "USB", "h", "Acme Voice"),
            node(r"USB\VID_1234&PID_0001&MI_00\6&1", "MEDIA", "h", "Acme Voice"),
            node(r"SWD\MMDEVAPI\{0.0.0.00000000}.{AAA}", "AudioEndpoint", "h", ""),
            node(r"SWD\MMDEVAPI\{0.0.1.00000000}.{BBB}", "AudioEndpoint", "h", ""),
        ];
        let r = run(&n, &[]);
        assert_eq!(r[0].device.kind, DeviceKind::Headset);
        assert_eq!(r[0].device.links, ["{0.0.0.00000000}.{aaa}", "{0.0.1.00000000}.{bbb}"]);
    }

    #[test]
    fn two_products_in_one_container_stay_apart() {
        let n = [
            node(r"USB\VID_046D&PID_C547\1", "USB", "x", "USB Receiver"),
            node(r"HID\VID_046D&PID_C547&MI_00\7&A", "Mouse", "x", ""),
            node(r"USB\VID_258A&PID_FFF1\2", "USB", "x", "Teclado Y"),
            node(r"HID\VID_258A&PID_FFF1&MI_00\7&B", "Keyboard", "x", ""),
        ];
        let r = run(&n, &[iface(&n[1].id, 1, 2, 0), iface(&n[3].id, 1, 6, 0)]);
        assert_eq!(r.len(), 2);
        assert!(r.iter().any(|f| f.device.kind == DeviceKind::Receiver));
    }

    #[test]
    fn missing_container_walks_up_to_the_usb_device() {
        let mut a = node(r"USB\VID_1532&PID_00B6\1", "USB", "", "Razer DeathAdder V3 Pro");
        let mut b = node(r"HID\VID_1532&PID_00B6&MI_00\7&A", "Mouse", "", "");
        a.container = None;
        b.container = None;
        b.parent = Some(a.id.clone());
        let r = run(&[a, b.clone()], &[iface(&b.id, 1, 2, 0)]);
        assert_eq!((r.len(), r[0].device.vendor.as_str()), (1, "Razer"));
    }

    #[test]
    fn bluetooth_reports_its_state_and_battery() {
        let mut a = node(r"BTHLE\DEV_AABBCC\7&1", "Bluetooth", "b", "");
        a.bus_name = None;
        a.name = Some("MX Master 3S".into());
        a.bt_connected = Some(false);
        a.battery = Some(55);
        let b = node(r"HID\{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&02046d_PID&b034&Col01\8&1", "Mouse", "b", "");
        let mut i = iface(&b.id, 1, 2, -1);
        i.usage_page = 1;
        let r = run(&[a, b], &[i]);
        let d = &r[0].device;
        assert_eq!((d.connection, d.connected, r[0].windows_battery), (Connection::Bluetooth, false, Some(55)));
        assert!(d.model.contains("MX Master 3S"), "{}", d.model);
    }
    #[test]
    fn monitors_come_from_edid() {
        let r = run(&[node(r"DISPLAY\GSM5B7F\5&1&0&UID1", "Monitor", "m", "LG ULTRAGEAR")], &[]);
        assert_eq!((r[0].device.vendor.as_str(), r[0].device.model.as_str()), ("LG", "ULTRAGEAR"));
    }
}
