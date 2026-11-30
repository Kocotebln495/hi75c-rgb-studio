# HI75C RGB Studio

Ứng dụng desktop Rust/native cho Windows 11 để vẽ màu theo phím, soạn frame, tạo một số hiệu ứng, xem trước timeline và lưu dự án JSON.

## Trạng thái phần cứng — chưa hoàn tất

Đã thấy các node Windows PnP mang VID/PID `258A:010C`, gồm HID `MI_00` và `MI_01` (một số collection `MI_01` được Windows mô tả là vendor-defined). Trên lần kiểm tra gần nhất, hidapi không liệt kê interface này dù PnP báo `Started`. Tên sản phẩm PnP là chung chung nên đây mới là ứng viên, chưa đủ xác nhận chính xác HI75C dây hay HI75C Pro. App **chưa có thao tác mở HID handle hoặc gửi lệnh**; trước đây chỉ dò ứng viên. Capture `abc.pcapng` ghi lúc LEOBOG ONE đổi hiệu ứng dựng sẵn; có feature-report HID 520 byte chứa thao tác đổi cấu hình và profile hiệu ứng, nhưng **không chứng minh lệnh tô RGB độc lập từng phím**. Vì vậy nút Kết nối HID và các nút áp dụng/dừng/khôi phục phần cứng đang khóa. Không khẳng định app đã kết nối hay đổi đèn trên bàn phím thật.

Giao thức gần giống tài liệu của một bàn phím AULA khác không được dùng để điều khiển HI75C. Không flash firmware.

## Build trên Windows 11

Cài Rust stable (ví dụ `winget install --id Rustlang.Rustup -e`) và Visual Studio Build Tools với workload **Desktop development with C++** (MSVC), kèm **Windows 11 SDK** hoặc **Windows 10 SDK** trong Visual Studio Installer > Modify > Individual components. Rust cần `link.exe` của MSVC và các thư viện hệ thống Windows như `kernel32.lib` trong SDK. Microsoft hướng dẫn cài workload và thêm component trong [Visual Studio Installer](https://learn.microsoft.com/en-us/cpp/build/vscpp-step-0-installation).

Mở **Developer PowerShell for VS 2026** từ Start menu, rồi chạy tại thư mục này:

```powershell
cargo check
cargo test
cargo run --release
```

Hoặc từ PowerShell thường, nạp môi trường compiler trước khi build:

```powershell
cmd.exe /c 'call "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" && "%USERPROFILE%\.cargo\bin\cargo.exe" run --release'
```

Tạo executable:

```powershell
cargo build --release
# target\release\hi75c-rgb-studio.exe
```

Cargo cần tải crate ở lần build đầu; ứng dụng không tải thư viện hay tài nguyên khi chạy.

## Dùng app

- Bấm phím trên sơ đồ để chọn; chọn màu rồi bấm **Tô phím đã chọn**. Nút **Cọ** tô trực tiếp khi bấm phím.
- **Tẩy**, **Đổ màu**, **Lấy mẫu** là các công cụ trong editor; chọn màu phẳng/rainbow/sóng/chạy màu để sinh một frame.
- Tạo/nhân đôi/xóa frame, đổi thời lượng, xem trước/lặp và chỉnh tốc độ ở timeline.
- Lưu/mở dự án JSON bằng nút trên thanh tiêu đề.
- Các màu và animation hiện chỉ được xem trước trong app. Nút phần cứng an toàn bị khóa cho tới khi xác minh payload RGB từng phím trên đúng firmware HI75C dây.

## Chẩn đoán USB/HID

- Bấm **Quét USB**. App dò HIDAPI và gọi `pnputil /enum-devices /connected /class HIDClass` ở chế độ chỉ đọc; không cần quyền Administrator.
- Mở **Chi tiết chẩn đoán USB** để xem VID/PID ứng viên, interface/collection Windows thấy, usage page/usage nếu HIDAPI liệt kê, và bước nào chưa chạy. App không hiển thị đường dẫn HID đầy đủ hoặc hậu tố instance.
- Nếu LEOBOG ONE đang mở, tự đóng nó rồi quét lại để thử xung đột. App không tự tắt tiến trình. Kết quả `Started` của PnP chỉ xác nhận Windows có node thiết bị; không chứng minh app đã mở handle.
- Kết nối HID đang khóa vì hidapi hiện không thấy path để mở, còn interface vendor-defined `MI_01` chưa được chứng minh là interface RGB của HI75C dây. Không gửi lệnh đoán.
- Để hoàn tất chẩn đoán khi vẫn không thấy interface trong hidapi: gửi nội dung **Chi tiết chẩn đoán USB** và xác nhận LEOBOG ONE đã đóng trong lần quét. Nếu HIDAPI liệt kê interface nhưng không rõ chức năng, cần report descriptor/usage page và tài liệu hoặc capture có thao tác RGB tự định nghĩa trên đúng HI75C dây.

## Phần còn cần để hoàn tất điều khiển thật

Capture hiện tại đổi effect dựng sẵn, không có thao tác per-key. Cần có công cụ hoặc firmware hiện tại thực sự hỗ trợ tùy chỉnh từng phím để phát sinh capture đối chứng (ví dụ chọn màu một phím hoặc thay màu một key trong chế độ tự định nghĩa), hoặc tài liệu giao thức chính xác cho model HI75C dây và xác nhận firmware. Sau đó kiểm tra trên chính thiết bị, so sánh payload trước/sau và mới triển khai driver HID. Đóng LEOBOG ONE khi kiểm tra quyền sở hữu HID để tránh xung đột. Không gửi lệnh phỏng đoán.

## Cấu trúc

- `src/model.rs`: dự án/frame/màu, bố cục editor, hiệu ứng và nội suy.
- `src/project_io.rs`: lưu/mở JSON.
- `src/device.rs`: ranh giới thiết bị, hiện từ chối gửi lệnh chưa xác minh.
- `src/ui.rs`: giao diện native egui.

Editor quét VID/PID ứng viên `258A:010C` khi mở app. Đây chỉ là nhận diện ứng viên USB, không đủ để xác nhận firmware là HI75C dây hay để chọn interface RGB. Sơ đồ phím lấy từ profile `Hi75 RGB Keyboard` cài trên máy; đối chiếu model/firmware chính xác vẫn cần thiết trước khi mở interface hoặc gửi lệnh RGB. Giữ Shift khi bấm phím để chọn nhiều phím.
