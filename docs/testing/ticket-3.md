# Kiểm tra ticket #3

## Đã triển khai

Nhấn phần ảnh có alpha để nhấc mèo, giữ điểm nắm theo con trỏ trong vùng chơi.
Win32 capture chuột cho tới khi thả hoặc mất capture. Cú rơi bỏ vận tốc cũ,
gia tốc 1800 pixel/s², không hất ngang; khung hình trễ vẫn dừng tại mép.
Tư thế chùng chân kéo dài 180 ms, sau đó trở lại nghỉ. Ẩn/hện không để kẹt capture.

## Bằng chứng (2026-12-29)

- `cargo test --all-targets --locked`: 9 bài đạt, 1 desktop opt-in bỏ qua mặc định.
- Bốn bài trong `tests/falling.rs`: giữ điểm nắm, gia tốc, cú rơi cao/thấp,
  nhấc lại khi rơi, góc màn hình, mất capture qua sự kiện release, khung hình dài,
  cùng thời gian chia thành nhiều bước và tư thế tiếp đất không lặp.
- `cargo test --test windows_desktop -- --ignored --test-threads=1 --nocapture`:
  1 bài đạt. Gửi input chuột thật vào thân mèo của host Windows, kiểm tra capture,
  kéo ngang 80 pixel/lên 240 pixel và thả. Host đáp thẳng dưới điểm thả,
  không tự kích hoạt. Sau đó thử lại menu Ẩn/Hiện/Thoát.
- Bài desktop còn gửi `WM_CANCELMODE` khi đang giữ chuột, đợi bé đáp trước
  khi gửi button-up, rồi nhấc lại thành công: kiểm tra đường hủy/capture của host
  thay vì chỉ gọi `Session::release`. Đây là sự kiện hủy mô phỏng, không phải
  bằng chứng một ứng dụng ngoài thật sự lấy capture.
- Review hai trục: không thấy lỗi chức năng trong scope; đã thêm guard nhả chuột
  khi test lỗi, gom phép vẽ chùng chân vào sprite và bổ sung ca hủy capture.
- Mép trong kiểm thử là fixture trên desktop thật, không phải taskbar thật.
  Không thay cấu hình Windows. Chưa có quan sát kéo bằng tay trên taskbar phía dưới.

## Kiểm tra thủ công còn lại trước phát hành

- [ ] Kéo mèo từ sát mép lên đỉnh, giữ, thả và nhấc lại bằng tay trong lúc rơi.
- [ ] Quan sát chùng chân, xuyên chuột và độ mượt trong ứng dụng phóng to.
- [ ] Thử chuyển ứng dụng/mất capture trong khi kéo.
