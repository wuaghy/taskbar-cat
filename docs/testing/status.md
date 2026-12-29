# Trạng thái nghiệm thu

Không coi build thành công là đã nghiệm thu cài đặt, đăng nhập hoặc phát hành.

## Lần kiểm tra 2026-12-29 (sau triển khai #6)

| Lệnh | Kết quả quan sát |
| --- | --- |
| `cargo test --release --all-targets --locked` | 19 đạt, 2 desktop opt-in bỏ qua mặc định; gồm kiểm tra mutex qua tiến trình con và thay đổi hình học vùng chơi |
| `cargo test --release --locked --test windows_desktop -- --ignored --test-threads=1 --nocapture` | 2 đạt; input chuột, capture/hủy capture, menu và tạo lại icon thật với thông báo mô phỏng; mở hai tiến trình production |
| `cargo clippy --locked --all-targets -- -D warnings` | Đạt |
| `cargo fmt --check` | Đạt |

Các lệnh trên đã chạy lại trên source cuối của #6. Bài production xác nhận
bản mở thứ hai thoát, bản đầu còn sống; taskbar phía dưới không được phát hiện.
Không thay startup thật, DPI hoặc restart Explorer trong lần kiểm tra này.
Chi tiết riêng nằm trong `ticket-2.md` đến `ticket-6.md`.

## Cần người dùng hoặc môi trường thử riêng

- #4: thao tác startup thật và đăng xuất/đăng nhập bật/tắt. Không tự đăng xuất
  phiên làm việc hiện tại. Vì vậy #4 còn mở và #7 chưa bắt đầu.
- #6: đổi DPI 100/125/150% và restart Explorer thật trong phiên được phép.
- #7: máy Windows sạch/VM để thử MSI cài mới/nâng cấp/gỡ và đường dẫn Unicode.
- #8: chủ repo chốt tên phát hành, kiểu vẽ và giấy phép mã nguồn/quyền phân phối;
  cần nghiệm thu gói offline, không-Rust, số liệu hiệu năng và các blocker xong.

Không thấy công cụ Hyper-V, VMware, VirtualBox hoặc Windows Sandbox ở các
đường dẫn cài tiêu chuẩn trong lần kiểm tra này. Chưa được cấp một VM sạch.
Không công bố GitHub Release hoặc tự chọn giấy phép thay chủ repo.
