import type { PRO_SEARCH } from '../proSearch'
import { security } from './proSecurity'
import { catalog } from './proSkills'

export const PRO_SEARCH_VI: typeof PRO_SEARCH = {
  pro: {
    title: 'Rust Anything Pro',
    description: 'Khoảng tăng tốc, skill chuyển đổi, bảng giá và cách thanh toán',
    body: 'bảng giá chi phí mua trả tiền thanh toán thẻ tín dụng thẻ ghi nợ gói tháng 90 ngày gói năm đăng ký gia hạn hủy gói hoàn tiền hóa đơn nhóm doanh nghiệp tăng tốc chi phí token ví dụ skill chuyển đổi bang gia thanh toan mua goi huy hoan tien hoa don tang toc Visa Mastercard American Express Discover Apple Pay Google Pay pricing',
  },
  security: {
    title: 'Kiểm tra và sửa lỗi bảo mật với Pro',
    description: 'Kiểm tra quyền, dữ liệu riêng tư, cách xử lý yêu cầu và tệp phát hành ngay trên máy bạn',
    body:
      'bảo mật quyền session sự kiện trùng lặp log nhạy cảm bao mat security_list security_get ' +
      Object.entries(security.names).flat().join(' '),
  },
  setup: {
    title: 'Thiết lập Pro',
    description: 'Kết nối MCP client của bạn',
    body: 'thiết lập cài đặt giấy phép thiet lap cai dat setup license key MCP client Claude Code Codex Cursor VS Code',
  },
  verify: {
    title: 'Cách kiểm chứng (tiếng Anh)',
    description: 'Mỗi bản chuyển được kiểm tra như thế nào',
    body: 'kiểm chứng kiểm tra bản chuyển quay về bản gốc phép đo kiem chung verify',
  },
  skill: 'Skill của Rust Anything Pro',
  skills: Object.entries(catalog.skills).map(([id, { title, description }]) => ({ id, title, description })),
}
