# Silk Taskbar và pin thiết bị không dây

Bản sửa này thêm hai thứ vào Silk Taskbar:

1. **Đảo "Pin" trên thanh** — hiện mức pin của chuột, tai nghe, bàn phím, tay cầm không dây.
2. **Dải kính liền sau toàn thanh** — một lớp kính lỏng chạy suốt chiều ngang thanh, các đảo nằm trên nó.

## Cách dữ liệu đi qua

Silk Taskbar **không** tự đọc thiết bị. Nó đọc file mà BatteryHub ghi sẵn:

```
%LOCALAPPDATA%\WirelessBattery\status.json
```

File này có sẵn từ BatteryHub 1.1.5, dành cho YASB, Rainmeter và script. BatteryHub xóa file khi
thoát. Không có file thì Silk Taskbar không hiện số pin, và không báo lỗi.

Khi đảo Pin đang bật, Silk Taskbar tự chạy `BatteryHub.exe`, không cửa sổ, nếu tìm thấy nó **cạnh `silk-taskbar.exe`** và
chưa có bản nào đang chạy. Nếu nó tự tắt thì được chạy lại, nhiều nhất mỗi phút một lần. Không tìm thấy thì không chạy gì.

## Cấu hình (config.toml, mục `[bar]`)

| Khóa | Mặc định | Ý nghĩa |
| --- | --- | --- |
| `plate` | `true` | Dải kính liền sau thanh. Tắt trong Cài đặt → Giao diện, hoặc đặt `false`. |
| `battery_file` | `""` | Đường dẫn file JSON khác. Để trống = đường dẫn mặc định ở trên. |
| `hidden_devices` | `[]` | Thiết bị không hiện trên thanh. Bật/tắt bằng nút con mắt trong bảng Pin hoặc trong *Cài đặt → Thanh*. |
| `device_kinds` | trống | Loại do bạn chọn cho từng thiết bị, ví dụ `speaker` hay `headset`. |
| `battery_app` | `""` | Đường dẫn `BatteryHub.exe` khác. Để trống = tìm cạnh `silk-taskbar.exe`. |

Đảo "Pin" bật/tắt trong **Cài đặt → Thanh → Đảo**.

## Chi phí khi chạy liên tục

- Dải kính: **một** sprite thêm vào compositor, làm mờ bằng GPU. Không tốn CPU.
- Đảo Pin: đọc một file vài KB mỗi **3 giây** khi đảo đang hiện, **15 giây** khi thanh đang ẩn hoặc
  đang chơi game. Tắt đảo thì không đọc nữa.
  Việc đọc chạy trong luồng riêng, không chặn giao diện.
- Không thêm dịch vụ nền, không thêm trình duyệt nhúng.

## Cần làm để chạy

Máy này không có Rust và MSVC, nên tôi **chưa build và chưa chạy thử**.

```
rustup target add x86_64-pc-windows-msvc
cargo test -p smooth-core
cargo build --release -p smooth-shell
```

Kết quả: `target\release\silk-taskbar.exe`. Chép `BatteryHub.exe` vào cùng thư mục nếu muốn tự chạy.

## Các file đã sửa

- `crates/core/src/battery.rs` (mới) — đọc và kiểm tra file JSON.
- `crates/core/src/lib.rs`, `config.rs` — đảo `Battery`, khóa `plate`, `battery_file`, `battery_app`.
- `crates/core/src/lang/*.txt` — thêm chữ "Battery" và "Glass behind the bar" cho 15 ngôn ngữ.
- `crates/shell/src/state.rs`, `jobs.rs`, `app.rs` — đọc file, nhịp cập nhật, tự chạy BatteryHub.
- `crates/shell/src/views/{mod,bar,widgets,settings}.rs` — đảo, bảng chi tiết, công tắc.
- `crates/shell/src/overlay.rs` — dải kính liền (`lay_plate`).

## Cài đặt trong ứng dụng

Khi đảo Pin đang bật, *Cài đặt → Thanh* có hai ô nhập:

- **Battery file** — file JSON khác. Để trống = file mặc định của BatteryHub.
- **Battery program** — `BatteryHub.exe` khác. Để trống = tìm cạnh `silk-taskbar.exe`.

Bấm Enter hoặc rời ô để lưu. Đường dẫn dán kèm dấu ngoặc kép cũng được.

## Thêm sau

- **Chủ đề "Giống Trình quản lý tác vụ"** — trong *Cài đặt → Giao diện → Chủ đề*.
  Nó đọc chế độ Sáng/Tối của ứng dụng Windows (`AppsUseLightTheme`), nên Silk Taskbar cùng sáng/tối với
  Task Manager, kể cả khi thanh tác vụ đặt chế độ khác. Màu nhấn vẫn lấy từ Windows.
- **Hiện màn hình nền ở cuối phải thanh** — bật/tắt trong *Cài đặt → Thanh → Đảo*.
  Để con trỏ ở đầu phải thanh khoảng 0,3 giây thì ẩn/hiện mọi cửa sổ, giống nút *Show desktop*
  của Windows. Mỗi lần để con trỏ ở đó làm một lần; rời ra rồi quay lại thì làm lần nữa.
  Bấm chuột trái ở đó cũng làm ngay. Mặc định là bật.

- **Loa và tai nghe** — BatteryHub báo cả hai là `headset`. Silk Taskbar đoán loa theo tên (JBL Flip, SRS, Soundbar, "Loa"…);
  đoán sai thì bấm nút loa/tai nghe trong bảng Pin để đổi.

## Điều chưa làm

- Dải kính chưa vẽ lại khi đổi độ phân giải giữa phiên chạy.
