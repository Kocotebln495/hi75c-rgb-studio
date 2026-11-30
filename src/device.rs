//! Hardware boundary. Identification is read-only. No per-key command has
//! been verified for this exact HI75C firmware, so this module never writes.
use std::process::Command;

pub struct DeviceState {
    pub status: String,
    pub diagnostics: Vec<String>,
}

impl DeviceState {
    pub fn new() -> Self {
        let mut device = Self {
            status: "Chưa quét thiết bị USB".into(),
            diagnostics: Vec::new(),
        };
        device.scan();
        device
    }

    pub fn scan(&mut self) {
        self.diagnostics.clear();
        let mut hidapi_candidates = Vec::new();
        let mut hidapi_error = None;
        match hidapi::HidApi::new() {
            Ok(api) => {
                for info in api
                    .device_list()
                    .filter(|d| d.vendor_id() == 0x258A && d.product_id() == 0x010C)
                {
                    hidapi_candidates.push(format!(
                        "HIDAPI: interface {} · usage page 0x{:04X}, usage 0x{:04X} · {} / {}",
                        info.interface_number(),
                        info.usage_page(),
                        info.usage(),
                        info.manufacturer_string().unwrap_or("không rõ hãng"),
                        info.product_string().unwrap_or("không rõ tên")
                    ));
                }
            }
            Err(error) => hidapi_error = Some(error.to_string()),
        }

        // hidapi can return an empty list on some Windows installations even
        // while PnP reports the connected HID interface. Use Windows' built-in
        // read-only enumerator as a detection fallback.
        let (pnp_nodes, pnp_error) = match Command::new("pnputil")
            .args(["/enum-devices", "/connected", "/class", "HIDClass"])
            .output()
        {
            Ok(output) if output.status.success() => {
                let listing = String::from_utf8_lossy(&output.stdout);
                (parse_pnp_nodes(&listing), None)
            }
            Ok(output) => (
                Vec::new(),
                Some(format!("pnputil thất bại (mã {}).", output.status)),
            ),
            Err(error) => (
                Vec::new(),
                Some(format!("không chạy được pnputil: {error}")),
            ),
        };

        self.diagnostics = hidapi_candidates.clone();
        if let Some(error) = hidapi_error.as_ref() {
            self.diagnostics
                .push(format!("HIDAPI khởi tạo lỗi: {error}"));
        } else if hidapi_candidates.is_empty() {
            self.diagnostics
                .push("HIDAPI: không liệt kê interface VID/PID 258A:010C.".into());
        }
        self.diagnostics.extend(pnp_nodes.iter().cloned());
        if pnp_nodes.is_empty() && pnp_error.is_none() {
            self.diagnostics
                .push("Windows PnP: không có node HID đang kết nối với VID/PID 258A:010C.".into());
        }
        if let Some(error) = pnp_error {
            self.diagnostics.push(format!("Windows PnP: {error}"));
        }
        self.diagnostics
            .push("Bước mở: HidApi::open_path chưa được gọi; chưa có lỗi mở handle để báo.".into());
        self.diagnostics.push(
            "Endpoint: chưa đọc/chọn endpoint; quét PnP/HIDAPI không chứng minh endpoint RGB."
                .into(),
        );
        self.diagnostics.push(
            "Model: mô tả PnP chung chung; VID/PID chưa phân biệt được HI75C dây với Pro.".into(),
        );
        self.diagnostics.push(
            "An toàn: chưa gửi lệnh USB/HID; interface RGB và giao thức từng phím chưa xác minh."
                .into(),
        );

        if !hidapi_candidates.is_empty() {
            self.status = format!(
                "Windows/HIDAPI thấy ứng viên 258A:010C ({} interface); chưa xác nhận model hoặc interface RGB.",
                hidapi_candidates.len()
            );
        } else if !pnp_nodes.is_empty() {
            self.status = "Windows thấy ứng viên 258A:010C, nhưng HIDAPI không liệt kê interface; chưa thể mở handle.".into();
        } else if let Some(error) = hidapi_error {
            self.status = format!("HIDAPI lỗi khởi tạo; PnP không tìm thấy ứng viên: {error}");
        } else {
            self.status =
                "Không thấy ứng viên HID 258A:010C đang kết nối trong HIDAPI hoặc Windows PnP."
                    .into();
        }
    }
}

fn parse_pnp_nodes(listing: &str) -> Vec<String> {
    let mut nodes = Vec::new();
    let normalized = listing.replace('\r', "");
    for block in normalized.split("\n\n") {
        let Some(instance_id) = value_after_colon(block, "Instance ID:") else {
            continue;
        };
        if !instance_id
            .to_ascii_uppercase()
            .contains("VID_258A&PID_010C")
        {
            continue;
        }

        let upper_id = instance_id.to_ascii_uppercase();
        let interface = token_after(&upper_id, "MI_")
            .map(|s| format!("MI_{s}"))
            .unwrap_or_else(|| "USB parent".into());
        let collection = token_after(&upper_id, "COL").map(|s| format!("Col{s}"));
        let description = value_after_colon(block, "Device Description:")
            .unwrap_or("thiết bị HID")
            .to_owned();
        let status = value_after_colon(block, "Status:").unwrap_or("không rõ trạng thái");
        let collection = collection.map_or_else(String::new, |c| format!(" {c}"));
        let node = format!("Windows PnP: {interface}{collection} · {description} · {status}");
        if !nodes.contains(&node) {
            nodes.push(node);
        }
    }
    nodes
}

fn value_after_colon<'a>(block: &'a str, label: &str) -> Option<&'a str> {
    block
        .lines()
        .find_map(|line| line.trim().strip_prefix(label).map(str::trim))
}

fn token_after<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let start = text.find(marker)? + marker.len();
    let token = text.get(start..start + 2)?;
    token
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then_some(token)
}

#[cfg(test)]
mod tests {
    use super::parse_pnp_nodes;

    #[test]
    fn pnp_diagnostics_keep_interface_but_hide_device_instance_suffix() {
        let listing = "Instance ID: USB\\VID_258A&PID_010C&MI_01\\private-suffix\r\nDevice Description: USB Input Device\r\nStatus: Started\r\n\r\nInstance ID: HID\\VID_258A&PID_010C&MI_01&Col03\\private-suffix\r\nDevice Description: HID-compliant vendor-defined device\r\nStatus: Started\r\n";
        let nodes = parse_pnp_nodes(listing);

        assert_eq!(nodes.len(), 2);
        assert!(nodes[0].contains("MI_01"));
        assert!(nodes[1].contains("MI_01 Col03"));
        assert!(nodes.iter().all(|node| !node.contains("private-suffix")));
    }
}
