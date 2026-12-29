# Ticket #4 — mã đã có, nghiệm thu đăng nhập còn chặn

## Đã triển khai

- Menu `Khởi động cùng Windows` đọc trạng thái thật từ giá trị `TaskbarCat`
  của `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (64-bit).
- Bật ghi đường dẫn tuyệt đối bản thực thi hiện tại trong dấu ngoặc kép;
  tắt chỉ xóa giá trị riêng đó. Lỗi registry được báo, không làm mất lệnh Thoát.
- Chạy từ source không tự ý bật startup. Cài MSI mặc định bật thuộc #7.
- Mutex `Local\TaskbarCat.Session` tồn tại trọn phiên chạy; mở thêm sẽ thoát
  trước khi tạo cửa sổ. Thoát ứng dụng không sửa giá trị tự chạy.

## Bằng chứng (2026-12-29)

`cargo test --all-targets --locked`: 12 bài đạt, 1 desktop bỏ qua theo mặc định.
Ba bài Windows mới kiểm tra:

1. Bật/tắt và mở lại kho cấu hình, đường dẫn có khoảng trắng/Unicode, thay
   đường dẫn, thao tác tắt lặp lại và giữ nguyên giá trị của ứng dụng khác.
2. Chỉ một holder của mutex, có thể lấy lại sau khi holder thoát.
3. Tiến trình con không lấy được mutex mà tiến trình cha đang giữ.

Test registry chạy trong `HKCU\Software\TaskbarCat\Tests\<PID>`, tự dọn nhánh
test. Không ghi Run thật, không thay cấu hình Frame Rust và không đăng xuất.

## Chưa nghiệm thu — không đóng #4

- [ ] Bật từ menu thật, thoát/mở lại và kiểm tra trạng thái được giữ.
- [ ] Bật rồi đăng xuất/đăng nhập thật: một bé xuất hiện.
- [ ] Tắt rồi đăng xuất/đăng nhập thật: không có bé; mở thủ công vẫn được.
- [ ] Mở đồng thời nhiều bản ứng dụng phát hành, kiểm tra đúng một mèo/biểu tượng.

Bổ sung khi làm #6: kiểm thử production đã mở hai tiến trình `.exe` nguồn thật.
Bản hai thoát thành công, bản đầu giữ host/khay và lệnh Thoát kết thúc tiến
trình. Taskbar thật trên máy không phải phía dưới, nên đây chưa phải quan sát
một mèo hiển thị sau đăng nhập hoặc thử trên gói phát hành.

Cần phiên Windows có taskbar phía dưới được phép đăng xuất, hoặc máy ảo
Windows tương đương. Không thay taskbar, bật startup thật hay đóng phiên làm
việc của người dùng chỉ để tạo bằng chứng. #7 phụ thuộc #4 nên chưa bắt đầu.
