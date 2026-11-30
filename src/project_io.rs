use crate::model::Project;
use std::{fs, path::Path};

pub fn save(path: &Path, project: &Project) -> Result<(), String> {
    let json = serde_json::to_string_pretty(project)
        .map_err(|e| format!("Không mã hóa được dự án: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Không ghi được tệp: {e}"))
}
pub fn load(path: &Path) -> Result<Project, String> {
    let data = fs::read_to_string(path).map_err(|e| format!("Không đọc được tệp: {e}"))?;
    let mut p: Project =
        serde_json::from_str(&data).map_err(|e| format!("JSON dự án không hợp lệ: {e}"))?;
    if p.format_version != 1 {
        return Err(format!(
            "Phiên bản dự án {} chưa được hỗ trợ",
            p.format_version
        ));
    }
    if p.frames.is_empty() {
        return Err("Dự án phải có ít nhất một frame".into());
    }
    for f in &mut p.frames {
        f.colors
            .resize(crate::model::KEY_COUNT, crate::model::Rgb::BLACK);
        f.colors.truncate(crate::model::KEY_COUNT);
        f.duration_ms = f.duration_ms.clamp(20, 10000);
    }
    Ok(p)
}
