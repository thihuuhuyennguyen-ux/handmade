Dưới đây là mẫu tệp `README.md` chuyên nghiệp, được thiết kế riêng cho dự án **Handmade Ledger (HML)** trên mạng lưới Stellar mà chúng ta vừa thảo luận. Tệp này giúp người xem (hoặc giám khảo nếu bạn đi thi hackathon) hiểu nhanh giá trị cốt lõi của dự án.

---

# 👜 Handmade Ledger (HML) – Stellar Handcraft Connect

**Handmade Ledger (HML)** là một giải pháp dApp xây dựng trên mạng lưới **Stellar**, giúp các nghệ nhân thủ công (như túi xách Origini, Tiramisu) kết nối trực tiếp với khách hàng toàn cầu, loại bỏ rào cản chi phí trung gian và thời gian thanh toán chậm của tài chính truyền thống.

---

## 🚀 Vấn đề & Giải pháp

* **Vấn đề:** Các nghệ nhân nhỏ lẻ gặp khó khăn khi bán hàng ra quốc tế do phí giao dịch ngân hàng cao (10-15%) và thời gian chờ đợi dòng tiền về (3-7 ngày).
* **Giải pháp:** Sử dụng hạ tầng của Stellar để phát hành **Asset Token** đại diện cho sản phẩm thực tế, cho phép thanh toán bằng **USDC** với chi phí cực thấp và tốc độ xác nhận gần như tức thì.

## 🛠 Tính năng Stellar sử dụng

* **Asset Issuance:** Phát hành các Token định danh cho từng dòng túi (Ví dụ: `ORIGINI`, `TIRAMISU`).
* **Trustlines:** Đảm bảo an toàn giao dịch, người dùng chỉ nhận đúng loại Token họ mong muốn.
* **Stellar DEX:** Tích hợp sẵn sàn giao dịch phi tập trung để nghệ nhân có thể quy đổi USDC sang XLM hoặc ngược lại một cách tự động.
* **Path Payments:** Khách hàng có thể trả bằng bất kỳ loại tiền nào họ có, Stellar sẽ tự động chuyển đổi sang loại tiền nghệ nhân yêu cầu.

## 📦 Cấu trúc Dự án (MVP)

1.  **Issuer Account:** Tài khoản phát hành, đại diện cho "xưởng sản xuất".
2.  **Distributor Account:** Tài khoản phân phối, dùng để nhận thanh toán từ khách hàng.
3.  **HML Token:** Đơn vị định danh hàng hóa kỹ thuật số trên chuỗi.

---

## 💻 Hướng dẫn Cài đặt & Chạy thử

### 1. Yêu cầu hệ thống
* Node.js v14+
* NPM hoặc Yarn
* Tài khoản Stellar Testnet (Tạo tại [Stellar Laboratory](https://laboratory.stellar.org/))

### 2. Cài đặt thư viện
```bash
npm install stellar-sdk
```

### 3. Cấu hình & Chạy mã nguồn
Thay thế các `Secret Key` trong file `index.js` bằng khóa của bạn:

```javascript
// Chạy lệnh sau để tạo Token và thiết lập Trustline
node index.js
```

---

## 📊 Tại sao chọn Stellar?

| Tiêu chí | Tài chính truyền thống | Stellar Network |
| :--- | :--- | :--- |
| **Phí giao dịch** | $20 - $50 (Swift) | < $0.00001 |
| **Tốc độ** | 3 - 5 ngày làm việc | 2 - 5 giây |
| **Tính minh bạch** | Thấp (Qua nhiều trung gian) | Tuyệt đối (Trên Ledger công khai) |
| **Khả năng mở rộng** | Khó khăn cho hộ kinh doanh nhỏ | Dễ dàng phát hành Asset riêng |

---

## 🛣 Lộ trình phát triển (Roadmap)

* [ ] **Giai đoạn 1:** Phát hành Token sản phẩm trên Testnet (Hoàn thành).
* [ ] **Giai đoạn 2:** Xây dựng giao diện Web (React) kết nối ví **Freighter**.
* [ ] **Giai đoạn 3:** Triển khai **Soroban Smart Contract** để tự động hóa việc hoàn tiền nếu đơn hàng không được xác nhận giao.

---

**Handmade Ledger** - *Bringing traditional craft to the digital frontier.* 🌟

---

Bạn có muốn tôi viết thêm phần **hướng dẫn sử dụng ví Freighter** (ví phổ biến nhất trên Stellar) để đưa vào mục cài đặt không?
