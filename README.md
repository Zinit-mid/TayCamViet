# TayCamViet

Ứng dụng Windows x64 bằng Rust cho tay DualShock 4, có giao diện tiếng Việt và cấu hình HidHide.

[Tải Tay Cầm Việt 0.5.0](https://raw.githubusercontent.com/Zinit-mid/TayCamViet/main/dist/TayCamViet-0.5.0.zip). Giải nén trước khi chạy. Từ bản 0.5, mở **Cập nhật → Kiểm tra cập nhật**. Khi ứng dụng báo đã tải xong, chọn **Cài và mở lại ứng dụng**. Hồ sơ đã lưu được giữ lại.

### Biên dịch và phát hành

Dùng Rust stable MSVC trên Windows x64. Chạy `cargo test --locked` và `cargo build --release --locked`. Khi phát hành, tăng phiên bản trong Cargo.toml, cập nhật Cargo.lock, đóng gói TayCamViet.exe tại gốc tệp `dist/TayCamViet-X.Y.Z.zip`, ghi phiên bản và SHA-256 của ZIP vào `update.json`, rồi đưa các thay đổi lên nhánh main trong cùng một commit. Ứng dụng đọc nguồn cập nhật từ kho này.
