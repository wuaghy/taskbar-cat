# Taskbar Cat

Ứng dụng Rust native cho một bé mèo trên mép thanh tác vụ Windows.

## Trạng thái hiện tại

Bản phát triển có hiển thị, nhấc/thả và hoạt động tự chủ ([#2](https://github.com/wuaghy/taskbar-cat/issues/2), [#3](https://github.com/wuaghy/taskbar-cat/issues/3), [#5](https://github.com/wuaghy/taskbar-cat/issues/5)):

- Một bé mèo pixel, nền trong suốt, không chiếm tiêu điểm bàn phím.
- Giữ chuột trái trên thân bé để nhấc, kéo lên và buông: bé rơi nhanh dần, chùng chân rồi nghỉ trên mép.
- Bé tự nằm, đi, chạy, nhảy và quay lại ở hai đầu, có khoảng nghỉ.
- Bấm xuyên vùng trong suốt quanh bé; không có nút riêng trên taskbar hoặc Alt+Tab.
- Bấm biểu tượng mèo trong khay hệ thống, hoặc nhấn chuột phải vào biểu tượng, để mở **Ẩn mèo**, **Hiện mèo**, **Thoát**. Nếu chưa thấy biểu tượng, mở vùng biểu tượng ẩn của Windows.
- Menu **Khởi động cùng Windows** bật/tắt tự chạy cho chính bản `.exe` hiện tại; mở nhiều lần trong cùng phiên chỉ giữ một bản. Mã đã có, nghiệm thu đăng nhập thật còn thiếu.
- Chưa có MSI hoặc bản GitHub Release.

Hiện chỉ hỗ trợ hiển thị mèo với **Windows 11 x64, thanh tác vụ phía dưới màn hình chính, không tự ẩn**. Khi taskbar chưa sẵn sàng hoặc bố cục không hỗ trợ, mèo tạm ẩn; host giữ biểu tượng khay với lý do trong tooltip và tự thử lại. Mã xử lý đổi hiển thị/khôi phục Explorer đã có, nhưng nghiệm thu DPI và restart Explorer thật còn thiếu.

## Chạy từ mã nguồn

Cài Rust stable với MSVC toolchain và Visual Studio Build Tools có bộ C++/Windows SDK. Tại thư mục dự án:

```powershell
cargo run
```

Nếu taskbar hiện không nằm dưới, xem thử trên một mép mô phỏng (không thay
taskbar) bằng `cargo run --release --example desktop_demo`.

Demo không có chức năng đăng ký startup. Chỉ bật startup từ bản ứng dụng chính
tại đường dẫn bạn sẽ giữ lại; đừng dùng binary build tạm làm đường dẫn cài đặt.

Tạo bản tối ưu và chạy trực tiếp:

```powershell
cargo build --release
.\target\release\taskbar-cat.exe
```

Ứng dụng không cần mạng sau khi build. Chạy từ source không tự bật startup; chỉ đăng ký tự chạy khi bạn bật **Khởi động cùng Windows** trong menu. Tắt lại trước khi xóa hoặc đổi đường dẫn `.exe`. Hãy thoát bản đang chạy trước khi build lại trên Windows.

## Kiểm thử

```powershell
cargo test
cargo check --all-targets
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Kiểm thử desktop là opt-in vì mở cửa sổ và menu thật, tạm di chuyển con trỏ và gửi thao tác chuột vào cửa sổ kiểm thử. Chạy riêng trong một phiên Windows đồ họa không có tương tác khác, sau khi thoát các bản Taskbar Cat đang chạy:

```powershell
cargo test --test windows_desktop -- --ignored --test-threads=1 --nocapture
```

Kiểm thử này dùng mép dưới mô phỏng trên desktop thật, không đổi taskbar của người dùng. Nó kiểm tra căn chân, xuyên chuột, không tự kích hoạt cửa sổ và chọn các lệnh menu thật. Kiểm tra thêm trên taskbar phía dưới thực tế theo [checklist nghiệm thu](docs/testing/ticket-2.md).

## Tài liệu và hình ảnh

- [Đặc tả](SPEC.md)
- [Thuật ngữ](GLOSSARY.md)
- [GitHub Issues](https://github.com/wuaghy/taskbar-cat/issues)

Bé mèo pixel tạm được vẽ trong mã nguồn của dự án, không lấy từ Frame Rust hoặc bộ ảnh bên ngoài. Phong cách hình ảnh và giấy phép phát hành cuối cùng chưa được chốt; repository public không tự cấp giấy phép mã nguồn.
