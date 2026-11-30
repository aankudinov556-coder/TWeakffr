//! Platform-independent parsers for the output of Windows tools. They live
//! outside `windows.rs` so they are unit-tested on every OS.

/// Decodes a file that may be UTF-16 LE/BE (with BOM) or UTF-8.
pub fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |data: &[u8], le: bool| {
        let units: Vec<u16> = data
            .chunks_exact(2)
            .map(|c| {
                if le {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, true),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, false),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        // UTF-16 LE without BOM: every second byte of ASCII text is zero
        [a, 0, ..] if *a != 0 => utf16(bytes, true),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Reads `<Settings><Enabled>…</Enabled></Settings>` from a Task Scheduler
/// XML definition. Missing element means enabled.
pub fn task_xml_enabled(xml: &str) -> bool {
    let lower = xml.to_ascii_lowercase();
    let Some(start) = lower.find("<settings>") else {
        return true;
    };
    let end = lower[start..]
        .find("</settings>")
        .map(|e| start + e)
        .unwrap_or(lower.len());
    // Only the <Enabled> that is a direct child of <Settings> counts; work on
    // bytes so non-ASCII text never splits a char boundary.
    let bytes = &lower.as_bytes()[start..end];
    let mut depth = 0i32;
    let mut i = 0;
    while i < bytes.len() {
        if depth == 1 && bytes[i..].starts_with(b"<enabled>") {
            let v = &bytes[i + b"<enabled>".len()..];
            let v = v.trim_ascii_start();
            return !v.starts_with(b"false");
        }
        if bytes[i] == b'<' {
            let tag_end = bytes[i..]
                .iter()
                .position(|&b| b == b'>')
                .map(|e| i + e)
                .unwrap_or(bytes.len() - 1);
            let tag = &bytes[i..=tag_end];
            if tag.starts_with(b"</") {
                depth -= 1;
            } else if !tag.ends_with(b"/>") && !tag.starts_with(b"<?") && !tag.starts_with(b"<!") {
                depth += 1;
            }
            i = tag_end + 1;
            continue;
        }
        i += 1;
    }
    true
}

/// Finds the first GUID (`8-4-4-4-12` hex digits) in `s`, lowercased.
pub fn find_guid(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let groups = [8usize, 4, 4, 4, 12];
    let total = 36;
    if b.len() < total {
        return None;
    }
    'outer: for start in 0..=b.len() - total {
        let mut pos = start;
        for (gi, &len) in groups.iter().enumerate() {
            for _ in 0..len {
                if !b[pos].is_ascii_hexdigit() {
                    continue 'outer;
                }
                pos += 1;
            }
            if gi < groups.len() - 1 {
                if b[pos] != b'-' {
                    continue 'outer;
                }
                pos += 1;
            }
        }
        // must not be part of a longer hex run
        if start > 0 && b[start - 1].is_ascii_hexdigit() {
            continue;
        }
        if pos < b.len() && b[pos].is_ascii_hexdigit() {
            continue;
        }
        return Some(s[start..pos].to_ascii_lowercase());
    }
    None
}

/// All GUIDs in `s` (lowercased).
pub fn all_guids(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(g) = find_guid(rest) {
        let idx = rest.to_ascii_lowercase().find(&g).expect("found above");
        out.push(g);
        rest = &rest[idx + 36..];
    }
    out
}

/// Parses `powercfg /query <scheme> <sub> <setting>`: the last two `0x…`
/// numbers are the current AC and DC indices (labels are localized, the
/// numbers are not).
pub fn power_query_values(output: &str) -> Option<(u32, u32)> {
    let mut nums = Vec::new();
    for line in output.lines() {
        if let Some(i) = line.rfind("0x") {
            let hex: String = line[i + 2..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            if let Ok(v) = u32::from_str_radix(&hex, 16) {
                nums.push(v);
            }
        }
    }
    if nums.len() < 2 {
        return None;
    }
    Some((nums[nums.len() - 2], nums[nums.len() - 1]))
}

/// Store package names are restricted to a safe alphabet before being
/// interpolated into PowerShell.
pub fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Normalizes a scheduled task path to the file location below
/// `System32\Tasks`, rejecting traversal.
pub fn task_file_rel(path: &str) -> Option<String> {
    let p = path.trim_start_matches('\\');
    if p.is_empty() || p.split('\\').any(|seg| seg == ".." || seg.is_empty()) {
        return None;
    }
    Some(p.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUERY_EN: &str = "\
Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)
  Subgroup GUID: 2a737441-1930-4402-8d77-b2bebba308a3  (USB settings)
    Power Setting GUID: 48e6b7a6-50f5-4782-a5d4-53bb8f07e226  (USB selective suspend setting)
      Possible Setting Index: 000
      Possible Setting Friendly Name: Disabled
      Possible Setting Index: 001
      Possible Setting Friendly Name: Enabled
    Current AC Power Setting Index: 0x00000001
    Current DC Power Setting Index: 0x00000000
";

    const QUERY_RU_RANGE: &str = "\
GUID схемы питания: 381b4222-f694-41f0-9685-ff5bb260df2e  (Сбалансированная)
  GUID подгруппы: 54533251-82be-4824-96c1-47b60b740d00  (Управление питанием процессора)
    GUID параметра питания: 893dee8e-2bef-41e0-89c6-b55d0929964c  (Минимальное состояние процессора)
      Минимальное возможное значение: 0x00000000
      Максимальное возможное значение: 0x00000064
      Приращение возможных значений: 0x00000001
      Единицы измерения возможных значений: %
    Текущий индекс параметра питания от сети: 0x00000005
    Текущий индекс параметра питания от батареи: 0x00000064
";

    #[test]
    fn power_query_en_and_ru() {
        assert_eq!(power_query_values(QUERY_EN), Some((1, 0)));
        assert_eq!(power_query_values(QUERY_RU_RANGE), Some((5, 100)));
        assert_eq!(power_query_values("Invalid Parameters"), None);
    }

    #[test]
    fn guid_detection() {
        let out = "Power Scheme GUID: 381B4222-F694-41F0-9685-FF5BB260DF2E  (Balanced)";
        assert_eq!(
            find_guid(out).as_deref(),
            Some("381b4222-f694-41f0-9685-ff5bb260df2e")
        );
        assert_eq!(find_guid("no guid here"), None);
        assert_eq!(find_guid("1381b4222-f694-41f0-9685-ff5bb260df2e"), None);
        let list = "Existing Power Schemes (* Active)\n-----\n\
            Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *\n\
            Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)\n";
        assert_eq!(all_guids(list).len(), 2);
    }

    #[test]
    fn task_xml() {
        let enabled = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2"><Triggers><LogonTrigger><Enabled>false</Enabled></LogonTrigger></Triggers>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><IdleSettings><StopOnIdleEnd>true</StopOnIdleEnd></IdleSettings><Enabled>true</Enabled></Settings></Task>"#;
        assert!(task_xml_enabled(enabled));
        let disabled = enabled.replace("<Enabled>true</Enabled></Settings>", "<Enabled>false</Enabled></Settings>");
        assert!(!task_xml_enabled(&disabled));
        let missing = "<Task><Settings><Hidden>true</Hidden></Settings></Task>";
        assert!(task_xml_enabled(missing));
        // trigger-level Enabled=false must not count
        let trig_only = "<Task><Triggers><TimeTrigger><Enabled>false</Enabled></TimeTrigger></Triggers><Settings><Hidden>true</Hidden></Settings></Task>";
        assert!(task_xml_enabled(trig_only));
    }

    #[test]
    fn utf16_decoding() {
        let s = "<Task>Привет</Task>";
        let mut le = vec![0xFF, 0xFE];
        for u in s.encode_utf16() {
            le.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_text(&le), s);
        let mut be = vec![0xFE, 0xFF];
        for u in s.encode_utf16() {
            be.extend_from_slice(&u.to_be_bytes());
        }
        assert_eq!(decode_text(&be), s);
        assert_eq!(decode_text(s.as_bytes()), s);
        let mut bom8 = vec![0xEF, 0xBB, 0xBF];
        bom8.extend_from_slice(s.as_bytes());
        assert_eq!(decode_text(&bom8), s);
    }

    #[test]
    fn package_names() {
        assert!(valid_package_name("Microsoft.BingNews"));
        assert!(valid_package_name("Microsoft.549981C3F5F10"));
        assert!(!valid_package_name("x'; Remove-Item C:\\ -Recurse; '"));
        assert!(!valid_package_name(""));
    }

    #[test]
    fn task_paths() {
        assert_eq!(
            task_file_rel(r"\Microsoft\Windows\Autochk\Proxy").as_deref(),
            Some(r"Microsoft\Windows\Autochk\Proxy")
        );
        assert_eq!(task_file_rel(r"\..\..\Windows\win.ini"), None);
        assert_eq!(task_file_rel(""), None);
    }
}
