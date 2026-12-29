# Taskbar Cat: bé mèo trên mép thanh tác vụ Windows

## Problem Statement

Tôi muốn một bé mèo ở cạnh mình khi làm việc trên Windows. Bé có thể nằm nghỉ, đi lại, chạy và nhảy dọc mép thanh tác vụ. Khi tôi nhấc mèo lên cao rồi buông chuột, tôi muốn thấy bé rơi và đáp xuống bằng chân, đúng chỗ tiếp giáp với thanh tác vụ. Tôi muốn tải ứng dụng từ GitHub, cài một lần và gặp lại bé sau mỗi lần đăng nhập.

## Solution

Taskbar Cat là tên tạm cho một tiện ích Windows viết bằng Rust. Người dùng tải bản dựng sẵn từ GitHub Releases. Khi đăng nhập, ứng dụng chạy nền và bé mèo xuất hiện trên mép thanh tác vụ. Người dùng có thể nhấc mèo ngay cả khi bé đang chạy, kéo lên màn hình rồi thả. Bé rơi từ điểm thả, chùng chân tại điểm đáp và sau đó tiếp tục sinh hoạt.

**Phạm vi đã xác nhận:** Rust, Windows, tải từ GitHub, tự chạy cùng máy, một bé mèo nằm, di chuyển, chạy, nhảy và có thể được kéo thả từ trên cao xuống mép thanh tác vụ.

**Giả định để nghiệm thu bản đầu:** Windows 11 x64, thanh tác vụ nằm ngang ở dưới màn hình chính, một bé mèo 2D, rơi thẳng và điều khiển qua khay hệ thống. Các lựa chọn này cùng những mặc định chi tiết bên dưới là đề xuất. Các tiêu chí nghiệm thu áp dụng cho cấu hình này đến khi phạm vi được điều chỉnh.

## User Stories

1. Là người dùng Windows, tôi muốn tải bản cài được đánh phiên bản trên GitHub Releases để có thể chọn đúng bản cho máy của mình.
2. Là người dùng, tôi muốn cài và mở ứng dụng mà không cần cài Rust để có thể dùng ngay.
3. Là người dùng, tôi muốn thấy bé mèo ngay khi mở ứng dụng lần đầu để biết ứng dụng đã hoạt động.
4. Là người dùng, tôi muốn bé tự xuất hiện sau mỗi lần đăng nhập Windows để khỏi phải mở ứng dụng thủ công.
5. Là người dùng, tôi muốn tắt hoặc bật lại việc tự chạy khi đăng nhập để kiểm soát các ứng dụng chạy nền.
6. Là người dùng, tôi muốn chỉ có một bé khi mở lại ứng dụng đang chạy để tránh nhiều bản cùng xuất hiện.
7. Là người dùng, tôi muốn bé nằm sát mép thanh tác vụ để trông như đang nằm nghỉ trên đó.
8. Là người dùng, tôi muốn bé tự đi dạo dọc mép thanh tác vụ để màn hình có chuyển động khi tôi không chạm vào bé.
9. Là người dùng, tôi muốn thấy bé thỉnh thoảng chạy nhanh hơn đi bộ để phân biệt được hai hành vi.
10. Là người dùng, tôi muốn bé tự nhảy lên rồi đáp lại trên mép thanh tác vụ để chuyển động có cảm giác tự nhiên.
11. Là người dùng, tôi muốn bé dừng hoặc quay đầu khi tới hai đầu thanh tác vụ để luôn có thể nhấc bé lên.
12. Là người dùng, tôi muốn nhấn giữ chuột trái trên thân bé đang nằm, di chuyển hoặc nhảy để nhấc mèo mà không phải đợi hoạt ảnh kết thúc.
13. Là người dùng, tôi muốn điểm tôi nắm trên thân mèo bám theo con trỏ để khi nhấc lên bé không đột ngột lệch khỏi tay.
14. Là người dùng, tôi muốn kéo bé tới gần đỉnh màn hình rồi thả để xem một cú rơi dài.
15. Là người dùng, tôi muốn bé rơi từ đúng điểm thả và nhanh dần để có thể nhìn theo chuyển động đến lúc tiếp đất.
16. Là người dùng, tôi muốn điểm đáp nằm ngay dưới điểm thả khi đủ chỗ để tôi có thể đặt bé ở phía mình muốn.
17. Là người dùng, tôi muốn bé tiếp đất bằng chân rồi trở lại sinh hoạt để không bị treo giữa không trung hoặc chìm vào thanh tác vụ.
18. Là người dùng, tôi muốn nhấc mèo lần nữa giữa cú rơi để đổi điểm thả mà không cần chờ bé đáp.
19. Là người dùng, tôi muốn thả bé gần mép hoặc ở góc màn hình mà vẫn nhìn thấy bé để có thể nhấc lại ngay.
20. Là người dùng, tôi muốn bấm được vào vùng trong suốt quanh bé và vào các nút trên thanh tác vụ để tiếp tục làm việc.
21. Là người đang gõ văn bản, tôi muốn bé di chuyển mà không giành tiêu điểm bàn phím để tôi không gõ nhầm sang ứng dụng khác.
22. Là người dùng, tôi muốn thấy bé khi cửa sổ làm việc được phóng to để bé vẫn ở cạnh tôi trong ngày.
23. Là người dùng, tôi muốn chân bé vẫn chạm đúng mép sau khi đổi độ phân giải hoặc tỷ lệ hiển thị để bé không lơ lửng.
24. Là người dùng, tôi muốn tạm ẩn và gọi bé trở lại từ khay hệ thống để có thể tập trung khi cần.
25. Là người dùng, tôi muốn thoát ứng dụng cho phiên hiện tại mà vẫn giữ lựa chọn tự chạy cho lần đăng nhập sau.
26. Là người dùng, tôi muốn bé hoạt động khi mất Internet để có thể sử dụng sau khi cài đặt ở bất kỳ đâu.
27. Là người dùng, tôi muốn sau khi nâng cấp chỉ bản mới tự chạy để không gặp lại bản cũ hoặc thấy hai bé.
28. Là người dùng, tôi muốn khi gỡ ứng dụng thì mục tự chạy của nó cũng được xóa để Windows không cố mở tệp đã mất.

## Implementation Decisions

### Yêu cầu nền tảng

- Xây dựng ứng dụng desktop độc lập bằng Rust cho Windows. Frame Rust là tham chiếu về trải nghiệm cài đặt, phân phối và chạy nền. Ứng dụng có danh tính, cài đặt và vòng đời riêng.
- Phân phối bản Windows dựng sẵn qua GitHub Releases. Hiểu “chạy cùng máy” là khởi chạy trong phiên đồ họa khi người dùng đăng nhập. Windows có thể trì hoãn ứng dụng khởi động; không cam kết số giây cố định.

### Thiết kế đề xuất cho bản đầu

- **Hiển thị:** dùng Win32 qua Rust để vẽ một cửa sổ nhỏ, nền trong suốt từng pixel, không viền, không có nút riêng trên thanh tác vụ hoặc mục riêng trong Alt+Tab. Hiện trên cửa sổ làm việc thông thường mà không kích hoạt cửa sổ mèo. Chỉ phần nhìn thấy của bé nhận thao tác nhấc mèo. Không sửa đổi Explorer hay đặt trước diện tích làm việc.
- **Mép thanh tác vụ:** lấy vị trí thanh tác vụ hệ thống và vùng làm việc của màn hình chính từ Windows. Với thanh nằm dưới, đường tiếp đất là cạnh trên của thanh. Dùng cùng hệ tọa độ cho con trỏ, khung hình và đường tiếp đất. Cập nhật vị trí khi cấu hình hiển thị thay đổi, kể cả giữa cú rơi.
- **Điểm tiếp xúc:** mỗi tư thế có mốc tiếp xúc riêng ở chân hoặc bụng. Căn mốc này theo mép thanh tác vụ, bỏ qua viền trong suốt của ảnh. Khi bé đổi tư thế trên mặt đất, mốc tiếp xúc vẫn nằm trên mép.
- **Hoạt động tự chủ:** bé luân phiên nằm, đi, chạy và nhảy với khoảng nghỉ. Khi tới giới hạn ngang, bé dừng hoặc quay lại. Có thể tái hiện một chuỗi hành vi trong kiểm thử bằng cách kiểm soát thời gian và lựa chọn ngẫu nhiên.
- **Nhấc mèo:** nhấn giữ trên thân bé sẽ ngắt hành vi hiện tại, kể cả nhảy hoặc rơi. Giữ nguyên khoảng cách giữa con trỏ và điểm nắm, trừ khi cần giới hạn vị trí để bé còn trong vùng chơi. Khi mất quyền nhận chuột giữa chừng, xử lý như thả tại vị trí hợp lệ gần nhất.
- **Rơi và tiếp đất:** bỏ vận tốc cũ khi nhấc mèo. Khi thả, bé rơi thẳng với gia tốc theo thời gian thực. Giữ vị trí ngang của điểm thả, chỉ điều chỉnh đủ để thân bé nằm trọn trong vùng chơi. Nếu chân đã sát hoặc vượt mép, đặt bé lên mép ngay. Nếu một khung hình đi quá điểm đáp, dừng tại mép, phát hoạt ảnh tiếp đất một lần rồi cho bé tự hoạt động lại.
- **Khay hệ thống:** cung cấp lệnh Ẩn/Hiện, Khởi động cùng Windows và Thoát. Khi ẩn, dừng cập nhật hoạt ảnh; khi hiện lại, đặt bé tại vị trí hợp lệ. Nếu thanh tác vụ tạm thời chưa sẵn sàng, chờ Windows cung cấp lại vị trí và khôi phục bé mà không cần mở lại ứng dụng.
- **Cài đặt và khởi động:** ưu tiên một gói MSI x64 cho người dùng hiện tại. Hiển thị rõ lựa chọn tự chạy, mặc định bật và cho phép đổi sau khi cài. Đăng ký đường dẫn bản đã cài. Nâng cấp giữ lựa chọn hiện có; gỡ cài đặt chỉ xóa mục tự chạy của Taskbar Cat. Mở nhiều lần trong một phiên vẫn chỉ có một phiên bản hoạt động.
- **Phát hành:** mỗi phiên bản có gói cài, ghi chú phiên bản và hướng dẫn bật/tắt tự chạy, thoát và gỡ cài đặt. Đóng gói sẵn hình ảnh để chạy offline. Xác minh quyền phân phối hình ảnh trước khi phát hành.

## Testing Decisions

**Điểm kiểm thử chính được đề xuất:** điều khiển một phiên ứng dụng bằng các sự kiện người dùng, thời gian và thay đổi môi trường hiển thị. Quan sát tư thế, vị trí tiếp xúc của bé và hành vi cửa sổ. Kiểm thử không phụ thuộc tên trạng thái nội bộ, số lần gọi API, cấu trúc mô-đun hoặc thứ tự các khung ảnh trung gian.

Dự án mới, chưa có mã nguồn hay mẫu kiểm thử để kế thừa. Kiểm thử tự động qua phiên ứng dụng bao phủ chuyển động, kéo thả và cách xác định điểm đáp. Kiểm tra tích hợp trên Windows thật hoặc máy ảo có phiên đồ họa bao phủ các hành vi chỉ hệ điều hành mới xác nhận được: chuột, tiêu điểm, khay hệ thống, cài đặt và đăng nhập.

| Tình huống | Kết quả nghiệm thu quan sát được |
| --- | --- |
| Để bé tự hoạt động với chuỗi hành vi có thể lặp lại | Quan sát đủ nằm, đi, chạy và nhảy; chạy nhanh hơn đi; sau cú nhảy chân về đúng mép; bé quay lại ở cả hai đầu. |
| Nhấc khi đang chạy, kéo lên cao, đứng yên rồi buông | Bé ngừng tự chạy, bám đúng điểm nắm, rơi từ điểm thả, nhanh dần và đáp thẳng bên dưới nếu đủ chỗ. |
| Thả từ sát mép, giữa màn hình và gần đỉnh | Cú rơi cao kéo dài hơn cú rơi thấp; chỉ có một lần tiếp đất mỗi cú rơi. Bé không xuyên xuống thanh tác vụ kể cả khi bỏ qua một số khung hình. |
| Nhấc giữa cú rơi rồi thả ở vị trí mới | Bé đáp dưới điểm thả mới, không quay về điểm đáp cũ. |
| Kéo đến hai góc dưới, thả trên thanh tác vụ hoặc mất quyền nhận chuột | Bé trở về vị trí nhìn thấy được trên mép, không mắc ở trạng thái bị giữ và vẫn nhấc lại được. |
| Đổi độ phân giải hoặc tỷ lệ 100%, 125%, 150% khi nằm và khi rơi | Sau khi ổn định, mốc tiếp xúc lệch tối đa một pixel vật lý so với mép hiện tại. |
| Gõ trong cửa sổ phóng to, bấm qua góc ảnh trong suốt, dùng Start và khay hệ thống | Bé vẫn hiện, chuyển động tự chủ không giành bàn phím; ứng dụng bên dưới và các nút Windows nhận đúng thao tác. |
| Ẩn, hiện, thoát và mở lại | Khi ẩn không còn vùng chặn chuột; có thể gọi bé trở lại. Thoát kết thúc tiến trình và giữ nguyên lựa chọn tự chạy. |
| Cài từ gói phát hành trên máy không có Rust, ngắt mạng và đăng nhập lại | Một bé xuất hiện nếu bật tự chạy; khi tắt và đăng nhập lại, ứng dụng chỉ chạy sau khi mở thủ công. |
| Mở hai lần, nâng cấp rồi gỡ cài đặt | Chỉ một bé trong phiên; sau nâng cấp bản mới tôn trọng lựa chọn tự chạy; sau gỡ không còn mục tự chạy của ứng dụng. |

Ghi nhận RAM, CPU khi nằm nghỉ và khi di chuyển, dung lượng gói và độ mượt khi kéo trên máy thử. Các con số hiệu năng đã thảo luận là mục tiêu tham khảo, chưa phải ngưỡng nghiệm thu.

## Out of Scope

Các mục sau được đề xuất để sau bản đầu, trừ khi người dùng chọn mở rộng phạm vi:

- Leo, bám hoặc nhảy giữa các cửa sổ ứng dụng; va chạm với biểu tượng desktop.
- Hất mèo theo quán tính, xoay trên không, đuổi chuột, vuốt ve, âm thanh, nhiều mèo và trang phục.
- Cam kết hỗ trợ Windows 10, nhiều màn hình, thanh tác vụ tự ẩn hoặc nằm ở cạnh khác, tự nhận diện trò chơi và video toàn màn hình.
- Bản ZIP portable, tự động tải bản cập nhật và cửa sổ cài đặt riêng.
- Thay đổi cài đặt hoặc tái sử dụng mã nguồn, hình ảnh của Frame Rust.

## Further Notes

- Thuật ngữ dự án: [Mép thanh tác vụ, nhấc mèo, điểm thả và điểm đáp](GLOSSARY.md).
- Kho công khai và nơi theo dõi issue đã chốt: [wuaghy/taskbar-cat](https://github.com/wuaghy/taskbar-cat). Chưa chốt tên phát hành, kiểu vẽ và giấy phép mã nguồn. Việc công khai kho và bản cài không tự quyết định giấy phép mã nguồn.
- Trước khi mở rộng sang nhiều màn hình, cần phân biệt vị trí thanh tác vụ hệ thống với vùng làm việc của từng màn hình. Các thanh công cụ khác cũng có thể làm vùng làm việc nhỏ lại.
- Tài liệu tham khảo: [cửa sổ trong suốt và vùng nhận chuột](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows), [vị trí thanh tác vụ](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shappbarmessage), [khởi động khi đăng nhập](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys), [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).
