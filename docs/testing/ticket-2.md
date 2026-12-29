# Kiểm tra ticket #2

## Phạm vi

Một bé mèo tĩnh trên mép thanh tác vụ phía dưới, khay hệ thống có Ẩn/Hiện/Thoát. Không bao gồm kéo thả hoặc tự khởi động.

## Kiểm thử tự động

- Kiểm thử phiên ứng dụng xác nhận mốc chân thay vì phần đệm ảnh chạm mép.
- Kiểm thử phiên ứng dụng xác nhận Ẩn, Hiện và Thoát, kể cả yêu cầu Hiện sau khi đã thoát.
- Kiểm thử Windows từ chối khởi chạy host với phiên đã ẩn.
- Kiểm thử desktop opt-in dựng host Windows thật tại một mép dưới mô phỏng. Cửa sổ nền riêng của bài kiểm thử nhận được click qua góc trong suốt và qua vị trí bé khi đã ẩn. Thân mèo vẫn là vùng nhận chuột.
- Kiểm thử desktop xác nhận cửa sổ không tự giành tiêu điểm lúc hiện lần đầu, có kiểu layered/tool-window/no-activate/topmost, và mở menu rồi click lần lượt Ẩn, Hiện, Thoát. Host và biểu tượng khay được giải phóng khi thoát.

Lệnh desktop nằm trong README. Phần mở menu trong bài kiểm thử gửi sự kiện shell vào host, sau đó tương tác với menu Win32 thật; chưa kiểm tra click vật lý vào biểu tượng do Explorer quản lý.

## Kiểm tra thủ công trên cấu hình được hỗ trợ

- [ ] Taskbar thật nằm dưới màn hình chính, không tự ẩn; chân bé chạm cạnh trên, không có nền chữ nhật.
- [ ] Phóng to trình soạn thảo và gõ: bé vẫn hiện, việc gõ không bị chuyển sang bé.
- [ ] Bấm Start, nút ứng dụng và vùng thông báo bình thường.
- [ ] Chuyển ứng dụng bằng Alt+Tab: không có mục riêng cho bé.
- [ ] Click biểu tượng khay hoặc dùng bàn phím mở menu; thử Ẩn, Hiện và Thoát.
- [ ] Mở menu khi bé đã ẩn rồi hủy bằng Escape hoặc click ra ngoài; menu đóng bình thường và có thể mở lại.
- [ ] Thoát ứng dụng: không còn tiến trình, cửa sổ hoặc biểu tượng khay của bé.

## Giới hạn bằng chứng trên máy phát triển

### Kết quả đã chạy (2026-12-29)

- `cargo test --all-targets`: 5 bài đạt, 1 bài desktop bỏ qua theo mặc định.
- `cargo test --release --all-targets --locked`: 5 bài đạt, 1 bài desktop bỏ qua theo mặc định.
- `cargo test --test windows_desktop -- --ignored --test-threads=1 --nocapture`: 1 bài desktop đạt; mở host, bấm xuyên nền và click menu Win32 thật trên desktop Windows.
- `cargo clippy --all-targets -- -D warnings`: đạt.
- `cargo build --release --locked`: đạt; tạo `target/release/taskbar-cat.exe`.
- Review độc lập hai trục trên diff mới so với `cb6746c`: không phát hiện lỗi chức năng trong phạm vi #2; đã bổ sung sổ kết quả và bỏ hằng số kích thước ảnh khỏi kiểm thử. Hai gợi ý bảo trì (hằng số ảnh và đoạn gửi click lặp) đã xử lý.

Windows của máy phát triển báo taskbar bên phải, nên không thay đổi cấu hình đó để kiểm tra checklist phía trên. Đường khởi động bình thường báo rõ bố cục chưa được hỗ trợ. Các kết quả desktop fixture không thay thế kiểm tra toàn bộ đường chạy trên taskbar phía dưới thật.
