# Ticket #6 — phục hồi môi trường, chờ nghiệm thu DPI/Explorer thật

## Đã triển khai

- Thống nhất tọa độ pixel vật lý, process DPI-aware v2. Tìm lại mép qua
  `WM_DISPLAYCHANGE`, `WM_SETTINGCHANGE`, `WM_DPICHANGED` và kiểm tra mỗi giây.
- Cập nhật giới hạn ngang và điểm đáp ngay cả khi đang rơi. Mốc chân vẫn
  theo cạnh trên taskbar; sprite giữ kích thước pixel vật lý.
- Chưa có taskbar hoặc bố cục không hỗ trợ: chỉ tạm ngừng/ẩn mèo, giữ host và
  lựa chọn Ẩn/Hiện. Tooltip khay nêu lý do. Tự thử lại, không bắt mở lại app.
- Nhận `TaskbarCreated`, tạo lại icon và phiên bản callback. Thử lại khi
  Explorer chưa sẵn sàng. Phục hồi không ghi đè lệnh Ẩn của người dùng.

## Bằng chứng 2026-12-29

- `tests/display.rs`: đổi kích thước vùng chơi tương ứng 100/125/150% rồi thu
  màn hình khi nằm và rơi. Mốc pixel đúng bằng mép, không sai quá một pixel;
  chờ/phục hồi, trạng thái Ẩn và hình học lỗi đều được kiểm tra.
  Đây là dữ liệu hình học mô phỏng, không phải đổi DPI Windows thật.
- Bài desktop xóa **chính icon của test**, xác nhận Shell không còn trả về
  icon, gửi `TaskbarCreated`, đợi icon thật xuất hiện lại. Thử menu sau phục hồi
  khi đang ẩn; gửi thông báo đổi hiển thị/DPI vào host fixture. Không restart
  Explorer, không thay tỷ lệ hiển thị máy người dùng.
- Bài production khởi chạy `.exe` thật, xác nhận host/khay còn hoạt động với
  taskbar hiện ở cạnh phải; bản mở thứ hai thoát thành công, bản đầu vẫn sống,
  lệnh Thoát kết thúc tiến trình. Không thay startup thật.

```text
Production singleton: second launch exited; real bottom taskbar detected: false. No startup setting changed.
test result: ok. 2 passed; 0 failed; 0 ignored; 1 filtered out
```

### Kiểm tra source cuối

| Lệnh | Kết quả quan sát |
| --- | --- |
| `cargo test --release --all-targets --locked` | 19 đạt, 0 lỗi, 2 desktop opt-in bỏ qua |
| `cargo test --release --locked --test windows_desktop -- --ignored --test-threads=1 --nocapture` | 2 đạt, 0 lỗi, 1 lọc khỏi lần chạy; 1,49 giây |
| `cargo clippy --locked --all-targets -- -D warnings` | Đạt |
| `cargo fmt --check` | Đạt |

### Review

- **Standards:** không tìm thấy vi phạm quy tắc repo đã ghi thành văn. Hai
  gợi ý mức thấp về lặp chuyển trạng thái hiển thị/tạm ngừng chưa cần refactor
  để hoàn thành phạm vi này.
- **Spec:** chưa tìm thấy sai lệch triển khai qua đọc mã; nghiệm thu vẫn thiếu
  đổi DPI/độ phân giải và restart Explorer thật. Thông báo gửi vào fixture
  không chạy truy vấn bố cục production và không thay thế các bước đó.

Hai review chỉ đọc mã, không chạy test hay thao tác GUI; kết quả lệnh ở trên
là từ lần thực thi riêng sau review.

## Chưa nghiệm thu — #6 vẫn mở

- [ ] Đổi DPI thật 100%, 125%, 150% trên taskbar phía dưới, khi nghỉ và khi rơi.
- [ ] Đổi độ phân giải thật, quan sát điểm đáp sau khi Windows ổn định.
- [ ] Restart Explorer thật trong VM/phiên được cho phép, sau đó dùng icon/menu.

Máy hiện có taskbar cạnh phải; không tự đổi cấu hình hoặc restart desktop
của người dùng. Fixture không thay thế các bước kiểm tra hệ điều hành trên.
