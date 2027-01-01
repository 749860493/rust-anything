import type { PAGE_TEXT } from '../../components/pro/ProPage'
import type { PricingText } from '../../components/pro/Pricing'
import type { BUDGET_TEXT } from '../../components/pro/SpeedBudget'
import type { SAMPLE_TEXT } from '../../components/pro/SampleVerdict'
import type { LOOKUP_TEXT } from '../../components/pro/LookupDemo'
import type { CHECKOUT_TEXT } from '../../components/pro/CheckoutExample'
import type { FAQ_TEXT } from '../../components/pro/Faq'
import type { SETUP_TEXT } from '../../components/pro/SetupGuide'
import type { SETUP_PAGE_TEXT } from '../../components/pro/SetupPage'
import type { PRO_FAQ } from '../proFaq'
import type { Sample } from '../proSample'

const button = { copied: 'Đã sao chép', manual: 'Hãy chọn rồi sao chép thủ công' }

export const page: typeof PAGE_TEXT = {
  title: 'Có đáng chuyển mã nguồn của bạn sang Rust không?',
  intro:
    'Bạn có thể đo miễn phí. Pro cho biết thêm khoảng tăng tốc sát thực tế và chi phí token trước khi bạn bắt đầu. {launch} mỗi tháng, hoặc trả một lần {days90} cho 90\u00a0ngày.',
  sample: 'Xem ví dụ',
  measure: 'Đo miễn phí (hướng dẫn tiếng Anh)',
  card: {
    title: 'Ví dụ: một tác vụ Python, 62% thời gian nằm ở một hàm',
    free: 'Tối đa (miễn phí)',
    pro: 'Sát thực tế (Pro)',
    cost: 'Chi phí token (Pro)',
    text: 'Với TypeScript, cùng số liệu đó cho ra 0.51–1.41×. Khi đó, bản chuyển thậm chí có thể chậm hơn bản gốc.',
  },
  worth: {
    title: 'CLI trả lời “Worth a closer look”?',
    intro:
      'Nghĩa là đáng xem kỹ hơn. Hãy xem hàm nào có thể đạt mục tiêu của bạn. [So sánh câu trả lời của bản miễn phí và Pro](#sample-answer) cho một tác vụ Python. Nếu CLI miễn phí khuyên giữ bản gốc, hãy dừng ở đó.',
    points: [
      [
        'Khoảng tăng tốc sát thực tế',
        'cho từng kế hoạch, thấp hơn mức trần đo được, dựa trên các bản chuyển đã ghi nhận từ ngôn ngữ lập trình của bạn.',
      ],
      [
        'Chi phí token và tỷ lệ đạt',
        'từ các bản chuyển do agent viết có kích thước tương tự, để bạn biết ngân sách trước khi bắt đầu.',
      ],
      [
        'Các hàm tốn thời gian nhất, cả một ứng dụng CLI hoặc một HTTP server.',
        'Khi đánh giá cả ứng dụng, kết quả còn tính thời gian khởi động và bộ nhớ của runtime.',
      ],
      ['Tên hàm và tên tệp không rời máy bạn.', 'Chỉ mã tham chiếu như u1, con số và tên package công khai được gửi đi.'],
    ],
    start:
      'Bắt đầu miễn phí với `rust-anything worth-it . -- python3 bench.py`. Thay lệnh đứng sau `--` bằng workload của bạn.',
    privacy:
      'Ước tính của Pro chỉ dùng mã tham chiếu ẩn danh, kích thước, tỷ lệ thời gian chạy và tên package công khai. Mã nguồn, tên tệp và tên hàm ở lại trên máy bạn. Bạn có thể xem lại yêu cầu trước khi gửi. Một số ngôn ngữ chưa có đủ bản chuyển đã ghi nhận để ước tính.',
    how: 'Kết luận được đưa ra như thế nào (tiếng Anh)',
    assess: 'Đánh giá trong Rustify (tiếng Anh)',
    alt: 'Rustify hiển thị kết quả đánh giá của Pro cho một dự án Python mẫu',
    caption: 'Trang Assess (Đánh giá) của Rustify với dữ liệu mẫu. [Xem bản demo](/brand/rustify-assess.gif)',
  },
  also: 'Pro còn có [{skills} skill chuyển đổi](#skills) và [{checks} bài kiểm tra bảo mật chạy trên máy bạn](#security).',
  http: {
    title: 'Đổi HTTP client thì có gì thay đổi?',
    text: [
      'Hỏi Pro xem trong Rust dùng gì thay cho Axios. Pro gợi ý Reqwest và chỉ ra một khác biệt có thể làm thay đổi cách ứng dụng của bạn xử lý yêu cầu thất bại.',
      'So sánh phản hồi trước và sau khi áp dụng cách sửa đề xuất, rồi chạy lại đúng bài kiểm tra đó trên máy bạn.',
    ],
    skills: 'Xem cả {skills} skill',
    study: 'Xem case study về dịch vụ đặt hàng',
  },
  after: {
    title: 'Sau khi thanh toán',
    text: 'Lấy license key từ Polar. Cấu hình MCP client trên máy bạn, rồi thử tra cứu một package để chắc chắn đã dùng được.',
    steps: 'Xem các bước thiết lập',
    portal: 'Cổng khách hàng (tiếng Anh)',
  },
  help: {
    title: 'Bạn có câu hỏi về Pro?',
    text: 'Rust Anything do [Erkam Yaman](/about) phát triển. Nếu có câu hỏi về sản phẩm hoặc thanh toán, hãy gửi email đến [hello@rustanything.ai](mailto:hello@rustanything.ai). Đừng gửi kèm license key.',
  },
}

export const pricing: PricingText = {
  title: 'Bảng giá Rust Anything Pro',
  note: 'Giá tính bằng USD. Gói tháng và gói năm tự gia hạn cho đến khi bạn hủy. Gói 90\u00a0ngày chỉ trả một lần.',
  billing: 'Chu kỳ thanh toán',
  period: { monthly: 'Tháng', days90: '90 ngày', yearly: 'Năm' },
  per: { monthly: '/ tháng', days90: '/ 90 ngày', yearly: '/ năm' },
  regular: 'Giá gốc',
  christmas: 'Giá Giáng sinh',
  withCode: 'Với mã giảm giá',
  once: 'Trả một lần bằng thẻ quốc tế, Apple Pay hoặc Google Pay',
  orOnce: 'Hoặc trả một lần {days90} cho 90\u00a0ngày',
  free: {
    name: 'Miễn phí',
    license: 'Giấy phép MIT',
    action: 'Bắt đầu với CLI (tiếng Anh)',
    benefits: [
      'Ghi lại hành vi của chương trình gốc',
      'So sánh đầu ra và chạy gate trên máy bạn',
      'MCP server cục bộ và skill quy trình làm việc',
      'Không cần tài khoản',
    ],
  },
  pro: {
    action: {
      monthly: 'Mua Pro, {launch} mỗi tháng',
      days90: 'Mua Pro 90 ngày, {days90}',
      yearly: 'Mua Pro một năm, {yearly}',
    },
    newTab: '(mở trong tab mới)',
    benefits: [
      'Biết khoảng tăng tốc và chi phí token trước khi chuyển mã nguồn Python, JavaScript hoặc TypeScript sang Rust',
      'Toàn bộ {skills} skill chuyển đổi',
      '{checks} bài kiểm tra bảo mật kèm gợi ý cách sửa',
      'Tra cứu không giới hạn crate và công thức chuyển sang Rust',
      'Dùng được trong Claude Code, Codex, Cursor và VS Code',
      'Giấy phép cho một lập trình viên',
    ],
    terms: {
      monthly:
        'Bạn thanh toán trên Polar. Mã giảm giá tự động áp dụng cho 100 người đầu tiên dùng mã. Chừng nào bạn còn giữ gói, giá vẫn là {launch} mỗi tháng, chưa gồm thuế. Hủy lúc nào cũng được.',
      days90:
        'Trả một lần {days90} và dùng Pro trong 90 ngày. Tính ra là {days90Month} mỗi tháng, chưa gồm thuế. Gói không tự gia hạn nên bạn không phải hủy gì cả.',
      yearly:
        'Thanh toán {yearly} mỗi năm. Trả theo tháng với giá gốc thì 12 tháng là {monthlyYear}. Nếu bạn được hưởng giá Giáng sinh theo tháng và giữ gói liên tục, 12 tháng là {launchYear}. Tất cả đều chưa gồm thuế.',
    },
  },
  company: {
    name: 'Gói công ty',
    once: 'trả một lần',
    action: 'Xem gói công ty (tiếng Anh)',
    benefits: [
      'Hai bản chuyển, không tính theo số người',
      'Toàn bộ {skills} skill dưới dạng tệp trong kho mã nguồn của bạn',
      'Tài liệu bàn giao ở lại với nhóm của bạn',
    ],
  },
  team: {
    name: 'Nhóm',
    seats: '2–25 người',
    per: '/ người dùng / tháng',
    note: 'Hiện chúng tôi vẫn tạo key cho từng người dùng bằng tay. Muốn mua gói Nhóm, hãy gửi email cho chúng tôi.',
    action: 'Gửi email để nhận báo giá',
    benefits: ['Mỗi lập trình viên có mọi thứ trong Pro', 'Một hóa đơn (invoice) cho cả nhóm', 'Ưu tiên hỗ trợ qua email'],
  },
  enterprise: {
    name: 'Doanh nghiệp',
    seats: 'Từ 26 người',
    note: 'Dành cho tổ chức lớn cần một gói riêng.',
    action: 'Liên hệ với chúng tôi',
    benefits: ['Mọi thứ trong gói Nhóm', 'Giá theo số lập trình viên của bạn', 'Linh hoạt đổi người dùng giữa các nhóm'],
  },
  maintainers: 'Bạn đang duy trì một dự án mã nguồn mở? Bạn có thể đủ điều kiện dùng Pro miễn phí 12 tháng.',
  eligibility: 'Xem điều kiện',
  subscribed: 'Đã có key?',
  setup: 'Thiết lập Pro',
  pay: {
    every: 'Mọi gói Pro đều nhận',
    also: '',
    names: {
      visa: 'Visa',
      mastercard: 'Mastercard',
      amex: 'American Express',
      discover: 'Discover',
      'apple-pay': 'Apple Pay',
      'google-pay': 'Google Pay',
      'wechat-pay': 'WeChat Pay',
      alipay: 'Alipay',
    },
    note: 'Apple Pay và Google Pay hiện ra khi thiết bị và trình duyệt của bạn hỗ trợ.',
    how: {
      title: 'Các bước mua',
      steps: [
        'Chọn gói rồi bấm nút màu cam ở trên. Trang thanh toán bằng tiếng Anh.',
        'Điền ô Email và chọn quốc gia của bạn ở mục Billing address (địa chỉ thanh toán).',
        'Chọn thẻ quốc tế, Apple Pay hoặc Google Pay, rồi bấm Subscribe now (gói tháng, gói năm) hoặc Pay now (gói 90\u00a0ngày).',
        'Sao chép license key hiện ra sau khi thanh toán, rồi làm theo [các bước thiết lập](/pro/setup) để kết nối agent của bạn.',
      ],
    },
  },
}

export const budget: typeof BUDGET_TEXT = {
  title: 'Chỉ chuyển một hàm thì có đạt mục tiêu không?',
  intro: 'Dùng kết quả profile của một lần chạy điển hình, hoặc thử luôn ví dụ có sẵn. Mọi phép tính chỉ chạy trong trình duyệt của bạn.',
  share: 'Thời gian nằm trong một hàm',
  goal: 'Mục tiêu tăng tốc cho toàn bộ lần chạy',
  aim: ['Hãy nhắm đến', 'cho hàm này.'],
  tooSmall: 'Một hàm là chưa đủ.',
  why: 'Trong một lần chạy 100 ms, hàm này phải giảm từ {share}\u00a0ms xuống còn khoảng {budget}\u00a0ms. Hãy benchmark nó trước khi chuyển thêm mã nguồn.',
  whyNot:
    'Phần còn lại của chương trình đã chiếm {rest} ms trong mỗi 100 ms, bằng hoặc vượt cả giới hạn {total} ms. Hãy profile một phần lớn hơn trước.',
  assumes: 'Phép tính giả định thời gian của các phần khác không đổi và lời gọi sang Rust không tốn thêm thời gian.',
  reach: 'Bản chuyển có đạt được {target}× không? Pro cho bạn khoảng tăng tốc sát thực tế và chi phí token.',
  plans: 'Xem Pro, từ {launch} mỗi tháng',
  compare: 'So sánh ước tính của bản miễn phí và Pro →',
  measure: 'Đo bằng CLI miễn phí (tiếng Anh) →',
  copy: 'Sao chép ghi chú đánh giá',
  copied: 'Đã sao chép ghi chú',
  manual: 'Ghi chú đánh giá để sao chép thủ công',
  brief: {
    title: 'Đánh giá chuyển đổi sang Rust · chỉ là kịch bản giả định',
    scenario: 'Một hàm chiếm {share}% thời gian chạy. Mục tiêu cho toàn bộ lần chạy là {goal}×.',
    assumes: 'Giả định thời gian của các phần khác không đổi và lời gọi hàm không tốn thêm thời gian.',
    possible:
      'Benchmark hàm này với mục tiêu tăng tốc {target}×. Trước khi triển khai, đo lại toàn bộ workload và so sánh đầu ra.',
    impossible: 'Chỉ riêng hàm này thì không đạt được mục tiêu. Hãy profile một phần lớn hơn trước khi chuyển.',
    stop: 'Dừng lại nếu hành vi thay đổi hoặc toàn bộ workload không đạt mục tiêu.',
  },
}

export const sampleText: typeof SAMPLE_TEXT = {
  title: 'Cùng một phép đo: bản miễn phí và Pro',
  question: 'Câu hỏi',
  free: 'CLI miễn phí',
  answered: 'Câu trả lời ngày {date}.',
  guide: 'Cách ước tính chi phí và mức tăng tốc (tiếng Anh)',
  plans: 'So sánh các gói Pro',
  target: 'Kiểm tra miễn phí mục tiêu tốc độ',
}

export const sample: Sample = {
  date: '28/12/2026',
  input:
    'Một tác vụ Python chạy mất 8.4 giây. Một hàm chiếm 62% thời gian chạy, một hàm khác chiếm 18%. Mục tiêu là toàn bộ lần chạy nhanh gấp 1.3 lần.',
  note: 'Số liệu đo là giả định. Cột Pro là câu trả lời của dịch vụ đang chạy thật cho những số liệu đó.',
  rows: [
    ['Kết luận', 'Đáng xem kỹ hơn', 'Đáng làm một phần: chuyển hàm thứ nhất'],
    ['Toàn bộ lần chạy, đã chuyển hàm thứ nhất', 'Tối đa 2.63x', '1.35x đến 2.28x'],
    ['Toàn bộ lần chạy, đã chuyển cả hai hàm', 'Tối đa 5.00x', '1.51x đến 3.63x'],
    ['Token của agent, hàm thứ nhất', '0.3M đến 3.9M, mọi ngôn ngữ', '0.37M đến 4.6M, tệp Python cỡ này'],
    ['Chi phí token, hàm thứ nhất', 'Không ước tính', '$0.06 đến $0.54 theo giá niêm yết của API'],
    ['Bản chuyển đã ghi nhận vừa khớp vừa chạy nhanh hơn', '21 trên 32, mọi ngôn ngữ', '10 trên 12 với Python'],
    ['Khi nào nên dừng', 'Bạn tự quyết định', 'Hết 4.6M token, hoặc sau vòng hai vẫn còn hơn 20% không khớp'],
  ],
  limit:
    'Pro không đưa ra chi phí token cho hàm thứ hai, vì tệp của nó nhỏ hơn mọi tệp đã ghi nhận. Với TypeScript, cùng số liệu đó cho ra 0.51x đến 1.41x cho hàm thứ nhất. Khi đó, bản chuyển thậm chí có thể chậm hơn bản gốc, nên Pro khuyên trước hết chỉ chuyển một hàm rồi đo lại.',
}

export const lookup: typeof LOOKUP_TEXT = {
  run: 'Chạy MCP cục bộ · 18/12/2026',
  intro:
    'Axios coi mọi phản hồi ngoài 2xx là lỗi. Kết quả tra cứu dẫn đến bài kiểm tra bên dưới: chỉ `status().is_success()` khớp với Axios ở mọi phản hồi.',
  inspect: 'Xem kết quả tra cứu',
  about:
    'Chúng tôi đã chạy Pro server trên máy mình với một tài khoản thử nghiệm. Mỗi khác biệt đều ghi rõ đã có kết quả kiểm tra chứng minh hay chưa (`verified`). Trong danh mục, cả mục này được đánh dấu là {state}.',
  reviewed: 'đã duyệt',
  unreviewed: 'chưa duyệt',
  saved: 'JSON của lần tra cứu đã lưu',
  question: 'Phản hồi nào bị tính là lỗi?',
  compared: 'Chúng tôi làm riêng một bài kiểm tra để so sánh Axios {axios} và Reqwest {reqwest}.',
  match: 'khớp',
  and: ' và ',
  result: 'Cách sửa đề xuất vẫn chấp nhận {remaining}. Khi kiểm tra đúng dải 2xx, kết quả khớp với Axios ở cả {n} phản hồi.',
  details: 'Xem từng kết quả và chạy lại',
  table: 'Kết quả theo mã trạng thái HTTP',
  legend:
    'Raw dùng `send()`. Fix thêm `error_for_status()`. Chúng tôi chỉ so sánh việc một phản hồi được tính là thành công hay lỗi. Phản hồi 302 không có header Location. Chuỗi chuyển hướng, việc parse JSON và chi tiết lỗi chưa được kiểm thử.',
  rerun: 'Clone kho mã về máy có Rust và Node.js là bạn chạy được bài kiểm tra này miễn phí.',
  source: 'Mã nguồn bài kiểm thử',
  results: 'JSON kết quả',
  axios: 'Tài liệu Axios về lỗi',
  reqwest: 'Tài liệu Reqwest',
  verifier: 'Xem công cụ miễn phí bắt được một phản hồi bị thay đổi (tiếng Anh)',
}

export const checkout: typeof CHECKOUT_TEXT = {
  kind: 'Case study · Dịch vụ đặt hàng',
  title: 'Bắt được lỗi phí giao hàng ngay tại mốc miễn phí',
  story: [
    'Trong quy trình đặt hàng mô phỏng này, **đơn từ $50 trở lên được miễn phí giao hàng**. Bản viết lại bằng Rust dùng `>` thay vì `>=`. Cả hai đơn đã ghi và 20 phép so sánh thêm đều đạt, vì không đơn nào rơi đúng vào mốc này.',
    'Chúng tôi khai báo mốc đó trong skill đánh giá chuyển đổi. Skill chỉ ra trường hợp còn thiếu: một đơn đúng $50. Phát lại đơn này bằng CLI miễn phí thì lộ ra $5 phí giao hàng bị tính sai.',
    'Sau khi sửa, cả ba đơn và 21 phép so sánh thêm đều khớp. Khi đưa lỗi trở lại, bài kiểm thử vừa thêm sẽ thất bại.',
  ],
  report: 'Báo cáo mẫu (PDF tiếng Anh, 3 trang)',
  run: 'Tự chạy bằng CLI miễn phí (tiếng Anh)',
  table: 'Phí giao hàng theo giá trị đơn',
  scope: 'USD · TypeScript sang Rust',
  head: ['Giá trị đơn', 'Bản gốc', 'Bản chuyển đầu', 'Sau khi sửa'],
  free: 'Miễn phí',
  error: 'Lỗi',
  note: 'Rust Anything v6.0.0 · Đầu vào giả lập. Bài kiểm tra này chỉ bao phủ phần tính phí giao hàng.',
}

export const faqText: typeof FAQ_TEXT = {
  title: 'Trước khi mua',
  maintainers: 'Dành cho người duy trì dự án mã nguồn mở',
  apply: 'Đăng ký để dùng Pro miễn phí 12 tháng, gia hạn được chừng nào bạn còn đủ điều kiện. Bạn cần đáp ứng một trong các điều kiện sau.',
  needs: [
    'Bạn duy trì một kho mã có ít nhất 1000 sao trên GitHub',
    '50 nghìn lượt tải mỗi tháng trên npm, PyPI, crates.io hoặc một registry tương tự',
    '10 người đóng góp bên ngoài có pull request được merge trong 12 tháng qua',
    'Bạn có tên trong danh sách maintainer của một dự án thuộc foundation hoặc một ngôn ngữ lập trình',
  ],
  action: 'Gửi liên kết kho mã để đăng ký',
}

export const questions: typeof PRO_FAQ = [
  {
    q: 'Pro có thêm gì so với CLI miễn phí?',
    a: 'CLI miễn phí đo một lần chạy, ghi lại bản gốc, so sánh bản chuyển và chạy gate. Pro thêm [khoảng tăng tốc sát thực tế và chi phí token](/pro#worth-it) dựa trên các bản chuyển đã ghi nhận, [tra cứu crate Rust](/pro#lookup) cho 392 thư viện và hàm có sẵn của JavaScript, Python, Java, Go, PHP, C# và Ruby, [skill chuyển đổi](/pro#skills) cho coding agent của bạn và [bài kiểm tra bảo mật chạy trên máy bạn](/pro#security).',
  },
  {
    q: 'Có cần Pro để kiểm chứng một bản chuyển không?',
    a: 'Không. CLI miễn phí đã ghi lại hành vi, so sánh đầu ra và chạy gate. Bạn có thể tự thêm bất kỳ đầu vào kiểm thử nào. Pro thêm các quy trình chuyên sâu để kiểm tra quy tắc nghiệp vụ và chuẩn bị báo cáo. Bạn vẫn cần tự xem lại các thay đổi và [kiểm tra hành vi sau cùng (tiếng Anh)](/verify).',
  },
  {
    q: 'Pro ước tính được mức tăng tốc cho những ngôn ngữ nào?',
    a: 'Python và JavaScript hoặc TypeScript. Chúng tôi chỉ đưa ra khoảng tăng tốc khi đã ghi nhận bản chuyển của ít nhất năm hàm khác nhau trong ngôn ngữ đó. Go, Ruby và Java chưa đủ, nên Pro sẽ trả lời “not enough evidence” (chưa đủ bằng chứng) thay vì đoán. [Phép đo miễn phí (tiếng Anh)](/docs/concepts/worth-it) vẫn dùng được cho các ngôn ngữ này.',
  },
  {
    q: 'Có bản dùng thử miễn phí không?',
    a: 'Không. Hãy bắt đầu với `rust-anything worth-it`, lệnh này miễn phí. Nếu nó khuyên giữ bản gốc thì bạn không cần Pro.',
  },
  {
    q: 'Pro có dùng được với Rustify không?',
    a: 'Có. Lưu key trong trang Assess (Đánh giá) của Rustify rồi bấm Score with Pro (Chấm điểm bằng Pro) để xem một dự án có đáng chuyển sang Rust không: kết luận, khoảng tăng tốc sát thực tế và chi phí token của từng kế hoạch. Tên hàm và tên tệp ở lại trên máy bạn. [Xem cách thiết lập](/pro/setup#rustify).',
  },
  {
    q: 'Báo cáo đạt thì coi như đã chuyển xong chưa?',
    a: 'Kết quả đạt chỉ nói về những phép so sánh bạn đã chạy. Báo cáo tách riêng bốn loại: trường hợp khớp, khác biệt đã chấp nhận, trường hợp bị bỏ qua và bằng chứng còn thiếu. Trước khi chuyển traffic, hãy xem lại các rủi ro còn lại, đo xem còn bao nhiêu lời gọi vẫn dùng bản gốc và [thử kế hoạch rollback (tiếng Anh)](/docs/guides/rollout).',
  },
  {
    q: 'Pro có hỗ trợ các dependency của tôi không?',
    a: 'Chỉ mục trên Pro server có 392 thư viện và hàm có sẵn của JavaScript, Python, Java, Go, PHP, C# và Ruby. Một số package không có crate Rust nào thay thế trực tiếp. Nếu một dependency cụ thể ảnh hưởng đến quyết định của bạn, hãy [hỏi chúng tôi xem đã có chưa](mailto:hello@rustanything.ai?subject=Pro%20package%20coverage) trước khi mua.',
  },
  {
    q: 'Pro server nhận được những gì?',
    a: 'Client của bạn gửi license key để xác thực và các tham số của tool như tên package, từ khóa tìm kiếm. Công cụ tìm chỗ còn thiếu và công cụ tạo báo cáo chạy trên máy bạn. Đừng đưa bản ghi, snapshot cơ sở dữ liệu hay license key vào prompt hoặc từ khóa tìm kiếm. Nhà cung cấp agent của bạn có chính sách dữ liệu riêng. Skill tải về có kèm một mã tham chiếu giấy phép ngắn trong SKILL.md, không bao giờ có tên hay email của bạn. CLI miễn phí không cần tài khoản và không gửi gì đi. Xem [trang quyền riêng tư (tiếng Anh)](/privacy).',
  },
  {
    q: 'Tôi có thể thanh toán bằng cách nào?',
    a: 'Mọi gói Pro đều nhận Visa, Mastercard, American Express và Discover. Apple Pay, Google Pay và Link (ví của Stripe) hiện ra trên Polar khi thiết bị và trình duyệt của bạn hỗ trợ. MoMo, ZaloPay và chuyển khoản ngân hàng thì không dùng được. WeChat Pay và Alipay chỉ có ở gói 90 ngày, khi địa chỉ thanh toán ở Trung Quốc đại lục, Hồng Kông hoặc Ma Cao.',
  },
  {
    q: 'Hết 90 ngày thì sao?',
    a: 'Bạn không bị trừ thêm tiền và key ngừng hoạt động. Muốn dùng tiếp, hãy mua thêm 90 ngày rồi dùng key mà Polar hiển thị sau khi thanh toán, hoặc chọn một gói tự gia hạn.',
  },
  {
    q: 'Ai xử lý thanh toán, thuế và việc hủy gói?',
    a: 'Polar nhận tiền và gửi hóa đơn (invoice). Trước khi trả tiền, hãy xem lại gói, tiền thuế và tổng tiền trên Polar. Gói tháng và gói năm tự gia hạn cho đến khi bạn hủy bằng liên kết quản lý gói trong biên lai hoặc qua [cổng khách hàng (tiếng Anh)](https://polar.sh/rust-anything/portal). Bạn vẫn dùng được đến hết kỳ đã trả tiền. Nếu có câu hỏi về hoàn tiền, hãy gửi email cho chúng tôi kèm mã đơn hàng. Xem [điều khoản (tiếng Anh)](/terms).',
  },
]

export const setupPage: typeof SETUP_PAGE_TEXT = {
  title: 'Thiết lập Rust Anything Pro',
  intro: 'Kết nối agent của bạn với MCP server do chúng tôi host. License key dùng để xác thực các yêu cầu gửi đến Rust Anything Pro.',
  stuck: 'Gặp trục trặc?',
  help: [
    '**Báo lỗi Unauthorized?** Kiểm tra xem gói đăng ký hoặc 90 ngày của bạn còn hiệu lực không, và client có đọc được key không. Ứng dụng mở từ biểu tượng trên desktop có thể có biến môi trường khác với terminal của bạn.',
    '**Không thấy server?** Kiểm tra cấu hình của client rồi khởi động lại client. Server cục bộ của CLI miễn phí và Pro server là hai server khác nhau.',
    'Cần giúp đỡ? Gửi tên client và thông báo lỗi, không kèm key, đến [hello@rustanything.ai](mailto:hello@rustanything.ai).',
    '[Quay lại Pro và bảng giá](/pro)',
  ],
}

export const setup: typeof SETUP_TEXT = {
  key: {
    title: '1. Lấy key từ Polar',
    text: 'Dùng key hiện ra sau khi thanh toán, hoặc mở [cổng khách hàng (tiếng Anh)]({portal}). Đừng để key lọt vào chat, ảnh chụp màn hình hay email hỗ trợ. Các ví dụ dưới đây chỉ tham chiếu đến key, không chứa key.',
  },
  client: {
    title: '2. Cấu hình client trên máy bạn',
    text: 'Chọn client của bạn. Giữ nguyên các tham chiếu biến trong ví dụ.',
    shell: 'Cách đặt key trong Bash hoặc Zsh',
    shellText:
      'Chạy lệnh này trong một terminal mà chỉ bạn nhìn thấy. Khi được hỏi, dán key vào (ký tự sẽ không hiện ra) rồi nhấn Enter. Mở client từ chính shell đó. Làm lại mỗi khi mở một phiên shell mới.',
    note: 'Đặt {env} bằng key của bạn trong môi trường dùng để mở client, rồi khởi động lại client từ môi trường đó. Đừng để key nằm trong lịch sử shell hay trong tệp của dự án.',
    copy: 'Sao chép thiết lập {client}',
    clients: [
      {
        where: 'Chạy trong terminal (Bash hoặc Zsh)',
        note: 'Giữ nguyên dấu nháy đơn để lệnh lưu tham chiếu biến chứ không lưu key. Kiểm tra bằng /mcp trong Claude Code.',
      },
      { where: 'Chạy trong terminal', note: 'Chạy codex mcp list để chắc chắn server đã được bật.' },
      {
        where: 'Gộp vào ~/.cursor/mcp.json',
        note: 'Giữ lại các mục khác trong mcpServers. Kiểm tra server trong phần cài đặt MCP của Cursor.',
      },
      {
        where: 'Gộp vào ~/.copilot/mcp-config.json trên máy đang chạy Copilot',
        note: 'Nếu dùng VS Code với GitHub Copilot, hãy đặt biến trên máy đang chạy Copilot. Nếu COPILOT_HOME đã được đặt, hãy dùng mcp-config.json trong thư mục đó. Giữ lại các mục khác trong mcpServers rồi mở một phiên Copilot mới.',
      },
    ],
  },
  check: {
    title: '3. Thử một lần tra cứu thật',
    text: 'Bảo agent của bạn chạy prompt này.',
    copy: 'Sao chép prompt',
    after:
      'Trong lịch sử gọi tool phải có một lời gọi `crate_lookup` thành công đến `{name}`. Nếu chỉ có câu trả lời của model thì chưa chắc đã kết nối được.',
  },
  security: {
    title: 'Chạy một bài kiểm tra bảo mật trên máy bạn',
    text: 'Bắt đầu với [ví dụ về hóa đơn](/pro#security). Phần bảo mật có các tool riêng và cần Python 3.11 trở lên.',
    copy: 'Sao chép prompt bảo mật',
    after: [
      'Tải từng đường dẫn trong danh sách bằng `security_get`, bắt đầu từ offset 0 và đi theo `next_offset` cho đến khi nó là null. Đối chiếu số byte và SHA-256 của từng tệp với manifest, rồi lưu các tệp cùng nhau vào một thư mục riêng mới.',
      'Đọc `GUIDE.md` và script trước, rồi chạy các ví dụ giả lập trong thư mục đó. Với bản chuyển bị lỗi, kết quả phải báo một lần ghi trái phép. Bản đã sửa phải khớp cả tám trường hợp. Đừng đưa log, thông tin đăng nhập và dữ liệu thu được của bạn vào chat.',
    ],
  },
  skills: {
    title: 'Cài một skill chuyển đổi',
    text: 'Chọn một việc trong [danh mục skill](/pro#skills). Bắt đầu với prompt này để xem các tệp của skill đánh giá chuyển đổi.',
    copy: 'Sao chép prompt cho skill',
    after: [
      'Đang dùng [Actionbook Rust Skills](https://github.com/actionbook/rust-skills)? Hãy bảo Pro server gọi `skills_list` với `{"rust_skill":"m01-ownership"}` để tìm các bài kiểm tra cho một lần sửa lỗi ownership. Thử [verify-ownership](/pro#verify-ownership) để xem hai handle có còn dùng chung các lần ghi không. Bộ lọc này chỉ cần tên skill.',
      'Bảo agent của bạn tải các tệp trong danh sách bằng `skill_get`, đi theo từng `next_offset` cho đến khi nó là null, rồi đối chiếu kích thước và SHA-256 của tệp với manifest. Lưu các tệp cùng nhau trong thư mục skill riêng của bạn. Đọc hướng dẫn trước khi chạy bất kỳ script nào.',
      'Skill đánh giá chuyển đổi cần Rust Anything v6 và Python 3.11 trở lên. Hãy chạy nó trên máy bạn và đừng đưa bản ghi thô vào chat. Bạn có thể thử [ví dụ đặt hàng (tiếng Anh)](/docs/introduction/quick-start#reproduce-the-checkout-example) với dữ liệu giả lập trước.',
    ],
  },
  rustify: {
    title: 'Dùng Pro trong Rustify',
    text: [
      'Trong [Rustify (tiếng Anh)](/docs/guides/rustify), mở **Assess** (Đánh giá, ⌘5), dán key vào ô **Pro key** rồi bấm **Save key** (Lưu key). Đo một workload, sau đó bấm **Score with Pro** (Chấm điểm bằng Pro) để xem kết luận, khoảng tăng tốc sát thực tế và chi phí token của từng kế hoạch.',
      'Rustify lưu key trong thư mục cấu hình của bạn (trên Mac là `~/Library/Application Support/rustify/pro-key`), chỉ bạn đọc được. **Forget key** (Quên key) sẽ xóa key đó. Việc đo và chuyển sang Rust vẫn chạy trên máy bạn và miễn phí. Key chỉ được gửi khi bạn bấm **Score with Pro**, cùng với mã tham chiếu (u1, d1...), con số và tên package công khai. **Show what is sent** (Hiện nội dung sẽ gửi) cho bạn xem trước yêu cầu đó.',
      'Nếu ở bước 2 bạn đã thêm Pro server vào cấu hình cấp user của Claude Code hoặc Codex, coding agent mà Rustify khởi chạy để viết bản chuyển cũng dùng được server đó.',
    ],
  },
  button,
}
