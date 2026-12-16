# QuestLens cho Windows x64

Bản thử nghiệm giai đoạn 1. Giữ nguyên dự án TayCamViet ở gốc kho. Tải cả nhánh để có đủ mã và tài nguyên.

## Cấu trúc

| Đường dẫn tương đối từ questlens | Trách nhiệm |
|---|---|
| src/main.tsx, src/style.css | Hub React, TypeScript và Tailwind |
| src-tauri/src/main.rs | Lệnh Tauri, menu khay và vòng đời WebView |
| src-tauri/capabilities | Giới hạn lắng nghe sự kiện cho cửa sổ main |
| crates/questlens-core/src/lib.rs | Điều hướng, kiểm thử độc lập |
| crates/tay-cam-viet | Quản lý tiến trình con, dùng chung kiểu Pad và biên dịch ../src/main.rs từ dự án gốc |
| ../src/engine.rs | Nhận trạng thái tay cầm trong ứng dụng gốc |
| ../vendor và ../driver-package | Thư viện và tài nguyên của Tay Cầm Việt |

## Build từ thư mục questlens

Windows x64, Rust stable MSVC, Visual Studio C++ Build Tools, Windows SDK, Node 22 và WebView2 Runtime.

```powershell
npm ci
npm run build
cargo test --locked --workspace
cargo build --locked --workspace --release --features questlens/custom-protocol
.\target\release\QuestLens.exe
```

Giữ QuestLens.exe và TayCamViet.exe cùng thư mục có quyền ghi. Cập nhật trong cửa sổ tay cầm chỉ áp dụng cho Tay Cầm Việt. Thoát bản tay cầm đang chạy trước khi thử để tránh hai tiến trình cùng xử lý thiết bị.

## Kiểm thử trước giai đoạn 2

- Mở Hub, chọn Tay Cầm Việt hai lần. Kiểm tra chỉ có một tiến trình con do Hub mở, hồ sơ cũ còn nguyên, kiểm tra nút bằng USB và Bluetooth.
- Thu vào khay, xác nhận cửa sổ bị hủy. Nhấp trái mở Hub, nhấp phải thử cả ba mục. Lặp lại sau khi đóng bằng X.
- Thoát Hub từ khay. Tay Cầm Việt có vòng đời riêng và cần thoát riêng.
- Ghi RAM, CPU và GPU khi rảnh trong 60 giây. Chưa có số đo hoặc xác nhận trên máy chơi game.

## Lộ trình chưa triển khai

2. Thêm overlay và bộ chọn vùng trong src-tauri. Dùng windows-rs cho hotkey và DXGI. Chuyển cạnh nhấn từ engine qua named pipe giới hạn người dùng hiện tại. Kiểm thử DPI khác nhau, nhiều màn hình và giữ nút không lặp.
3. Thêm profiles/crimson_desert.json cùng các module profile, ocr và store trong questlens-core. Kiểm thử OCR, FTS5 theo game và đo thời gian truy vấn cache dưới 200 ms.
4. Thêm Vision và tìm nguồn web, YouTube khi thiếu dữ liệu. Khóa trong Windows Credential Manager. Chỉ gửi vùng đã chọn khi người dùng bật dịch vụ. Kiểm thử mất mạng, lỗi 429 và cache hit không gọi API.
5. Thêm ba tầng gợi ý, Markdown đã lọc, trình phát chỉ tải khi mở, timestamp, QR và cài đặt. Kiểm thử đóng overlay dừng phát và giải phóng WebView.
