# Kiểm tra ticket #5

## Đã triển khai

Mèo tự chọn nằm/đi/chạy/nhảy, giữ mỗi hoạt động 2–3 giây và nghỉ giữa các
hoạt động. Nằm thấp có chớp mắt; đi đổi chân 45 pixel/s; chạy nghiêng người,
đổi chân biên độ lớn hơn với tốc độ 150 pixel/s; nhảy co chân theo quỹ đạo
gia tốc và dùng chung đường tiếp đất/chùng chân với cú rơi. Tới đầu vùng chơi
thì phản xạ và lật hướng ảnh; nhấc mèo ngắt mọi hoạt động ngay.

## Bằng chứng (2026-12-29)

- `cargo test --all-targets --locked`: xem kết quả cuối trong `docs/testing/status.md`; desktop là opt-in.
- `tests/activities.rs`: tư thế/hoạt ảnh khác nhau, chạy nhanh hơn đi, nhảy
  về đúng mép, nghỉ sau đáp, quay ở cả hai đầu, mọi hoạt động nhấc được.
- `Session::with_seed` tái hiện chuỗi với seed 1: 1.600 bước 50 ms quan sát
  đủ bốn loại hành vi; hai phiên có cùng seed/thời gian cho cùng vị trí/ảnh.
- Dừng timer hoạt ảnh khi ẩn; hiện lại đặt mèo hợp lệ và bắt đầu bằng nghỉ.
- Review đã tách fixture khỏi menu startup thật, giữ hướng ảnh khi chùng chân
  và dùng phiên điều khiển lựa chọn trong kiểm thử host để tránh trễ desktop làm
  mèo tự đi khỏi tọa độ chuẩn bị nhấc. Demo vẫn tự hoạt động; fixture kiểm thử
  chỉ nhận lựa chọn tường minh. Các ca thay đổi ảnh/hướng có kiểm thử hồi quy.

## Bản chạy thử

```powershell
cargo run --release --example desktop_demo
```

Demo dùng host Win32 thật với mép mô phỏng cách đáy vùng làm việc 100 pixel,
seed 1, không sửa taskbar người dùng. Thoát qua khay hệ thống. Đây không phải
MSI, không thay thế nghiệm thu taskbar phía dưới. Kiểu vẽ pixel là tạm thời;
chưa có xác nhận cuối về hình ảnh/tên/giấy phép để phát hành.
