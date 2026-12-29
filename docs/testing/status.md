# Trạng thái nghiệm thu

Không coi build thành công là đã nghiệm thu cài đặt, đăng nhập hoặc phát hành.

## Lần kiểm tra 2026-12-29 (sau triển khai #5)

| Lệnh | Kết quả quan sát |
| --- | --- |
| `cargo test --all-targets --locked` | 17 đạt, 1 desktop opt-in bỏ qua mặc định; gồm kiểm tra mutex qua tiến trình con |
| `cargo test --test windows_desktop -- --ignored --test-threads=1 --nocapture` | 1 đạt; input chuột, capture/hủy capture, ẩn/hiện/thoát trên desktop thật với mép mô phỏng |
| `cargo clippy --all-targets -- -D warnings` | Đạt |

Các lần build release và test release trước sửa cuối về mirror/fixture cũng đã
đạt; không dùng chúng thay cho kiểm tra source cuối. Chi tiết riêng nằm trong
`ticket-2.md`, `ticket-3.md`, `ticket-4.md`, `ticket-5.md`.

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
