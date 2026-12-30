import type { SECURITY_TEXT } from '../../components/pro/SecurityChecks'

export const security: typeof SECURITY_TEXT = {
  title: '{n} cách sửa lỗi bảo mật bạn tự kiểm chứng được',
  setup: 'Thiết lập phần bảo mật',
  intro:
    'Có trong gói Pro, Nhóm và Doanh nghiệp. Chạy một bài kiểm tra trên máy bạn với Python 3.11 trở lên, áp dụng cách sửa đề xuất vào mã nguồn của bạn, rồi chạy lại bài kiểm tra.',
  choose: 'Chọn một ví dụ bảo mật',
  names: {
    'access-policy': 'Kiểm soát truy cập',
    'session-revocation': 'Session hết hạn',
    'cookie-policy': 'Chính sách cookie',
    'origin-policy': 'Truy cập cross-origin',
    'cache-isolation': 'Cô lập cache',
    'data-erasure': 'Xóa dữ liệu',
    'event-replay': 'Chống phát lại sự kiện',
    'rate-limits': 'Rate limit',
    'log-redaction': 'Che dữ liệu trong log',
    'audit-trail': 'Audit log',
    'release-integrity': 'Tính toàn vẹn bản phát hành',
  },
  examples: {
    'access-policy': {
      title: 'Lần sửa bị từ chối. Hóa đơn vẫn thay đổi.',
      description:
        'Một người dùng thuộc nhóm khác thử sửa một hóa đơn riêng tư. Cả hai dịch vụ đều từ chối yêu cầu, nhưng chỉ bản chuyển để lại một lần ghi.',
      rows: [
        ['Quyết định', 'Từ chối', 'Từ chối', 'Từ chối'],
        ['Thay đổi được lưu', '0', '1', '0'],
      ],
      fix: 'Kiểm tra quyền truy cập hóa đơn trước khi lưu bất cứ thứ gì. Gửi lại lần sửa bị từ chối và xác nhận cơ sở dữ liệu không ghi nhận thay đổi nào.',
      scope: '8 trường hợp cho mỗi bản build: chủ sở hữu, thành viên cùng nhóm, người ngoài và người dùng ẩn danh.',
    },
    'session-revocation': {
      title: 'Đọc thêm được một lần sau khi session hết hạn.',
      description:
        'Bản chuyển vẫn cho session đọc dữ liệu đúng vào lúc chạm idle timeout. Một session khác vẫn sửa được dù chủ của nó vừa mất quyền. Chỉ một tick sau là không còn thấy cả hai lỗi này.',
      rows: [
        ['Đọc lúc hết hạn', 'Từ chối', 'Cho phép', 'Từ chối'],
        ['Sửa lúc bị hạ quyền', 'Từ chối', 'Cho phép', 'Từ chối'],
        ['Một tick sau', 'Từ chối', 'Từ chối', 'Từ chối'],
      ],
      fix: 'Từ chối session khi đến hạn, kể cả đúng tick hết hạn. Khi một vai trò thay đổi, hãy làm mới quyền cho mọi session đang hoạt động.',
      scope: '90 quyết định cho mỗi bản build, gồm đăng xuất, vô hiệu hóa, hết hạn và thay đổi vai trò.',
    },
    'event-replay': {
      title: 'Một sự kiện, hai lần commit.',
      description:
        'Sau khi khởi động lại, một handler nhận lại đúng sự kiện cũ. Nó báo đây là lần gửi trùng nhưng vẫn lưu thêm một thay đổi. Nhật ký của bên nhận cho thấy điều đó.',
      rows: [
        ['Phản hồi thứ hai', 'Trùng lặp', 'Trùng lặp', 'Trùng lặp'],
        ['Tổng số commit của sự kiện này', '1', '2', '1'],
      ],
      fix: 'Lưu tenant và event ID cùng với thay đổi trong một transaction. Đặt ràng buộc duy nhất (unique) để các lần gửi đồng thời chỉ commit được một lần.',
      scope: '7 lần gửi cho mỗi bản build, gồm một lần khởi động lại, dữ liệu xung đột và các yêu cầu chồng lên nhau.',
    },
    'log-redaction': {
      title: 'Một ghi chú riêng tư lọt vào log.',
      description:
        'Một ghi chú giả lập không hiện trong terminal nhưng lại nằm trong log có cấu trúc. Công cụ kiểm tra báo tên trường và nơi nó bị ghi ra, không in nội dung ghi chú.',
      rows: [
        ['stdout', 'Không có', 'Không có', 'Không có'],
        ['stderr', 'Không có', 'Không có', 'Không có'],
        ['Log có cấu trúc', 'Không có', 'Có', 'Không có'],
      ],
      fix: 'Chỉ ghi log các trường đã được duyệt, cả khi thành công lẫn khi có lỗi. Bỏ ghi chú ra trước khi ghi sự kiện có cấu trúc.',
      scope: '3 luồng đầu ra cho mỗi bản build, được kiểm tra xem có chứa trọn vẹn chuỗi đánh dấu giả lập nào không.',
    },
    'cookie-policy': {
      title: 'Đăng xuất rồi mà cookie ban đầu vẫn còn.',
      description:
        'Khi đăng xuất, bản chuyển xóa cookie ở một path khác. Khi gia hạn, nó còn làm mất HttpOnly. Nếu chỉ kiểm tra lúc đăng nhập thì sẽ bỏ sót cả hai thay đổi.',
      rows: [
        ['HttpOnly khi gia hạn', 'Có', 'Không', 'Có'],
        ['Còn sau khi đăng xuất', 'Không', 'Có', 'Không'],
      ],
      fix: 'Giữ HttpOnly ở mọi lần gia hạn. Xóa cookie bằng đúng tên, path và domain đã dùng khi tạo ra nó.',
      scope: '4 điểm kiểm tra cho mỗi bản build, từ lần cấp đầu tiên đến gia hạn, đăng xuất và hết thời gian chờ.',
    },
    'origin-policy': {
      title: 'Danh sách trang được phép đã rộng ra.',
      description:
        'Bản chuyển cho một origin không liên quan gửi kèm credentials. Trên route đã duyệt, nó còn làm mất header Vary, thứ báo cho cache biết phải phân biệt các origin.',
      rows: [
        ['Origin không liên quan', 'Từ chối', 'Cho phép', 'Từ chối'],
        ['Vary theo origin', 'Có', 'Không', 'Có'],
      ],
      fix: 'Chỉ cho phép credentials với các origin đã duyệt. Thêm Vary: Origin khi phản hồi phụ thuộc vào origin gửi yêu cầu.',
      scope: '10 snapshot phản hồi cho mỗi bản build. Hành vi của trình duyệt cần được kiểm thử riêng.',
    },
    'cache-isolation': {
      title: 'Tài khoản A thấy dữ liệu cache của tài khoản B.',
      description:
        'Sau khi cả hai tài khoản tải cùng một route, A mở lại route đó. Phiên bản nào cũng báo cache hit. Chỉ bản chuyển trả về chuỗi đánh dấu riêng của B.',
      rows: [
        ['Kết quả cache', 'Hit', 'Hit', 'Hit'],
        ['Dữ liệu hiện cho A', 'A', 'B', 'A'],
      ],
      fix: 'Đưa tài khoản và tenant vào cache key. Trước khi trả dữ liệu từ cache, hãy kiểm tra nó thuộc về ai.',
      scope: '6 yêu cầu cho mỗi bản build, với hai tài khoản đã đăng nhập và một khách.',
    },
    'data-erasure': {
      title: 'Bản ghi đã xóa quay lại sau khi khởi động lại.',
      description:
        'Đến hạn, bản ghi đã biến mất khỏi phần tìm kiếm và bộ lưu trữ. Khởi động lại thì một bản sao trong cache được khôi phục. Một bản ghi khác vẫn hiển thị trong suốt quá trình.',
      rows: [
        ['Khi đến hạn', 'Không còn', 'Không còn', 'Không còn'],
        ['Sau khi khởi động lại', 'Không còn', 'Còn', 'Không còn'],
      ],
      fix: 'Xóa bản sao trong cache và loại các bản ghi đã xóa khi dựng lại cache. Khởi động lại rồi kiểm tra cả hai bản ghi một lần nữa.',
      scope: '12 lần quan sát cho mỗi bản build trên bộ lưu trữ, tìm kiếm và cache. Các bản sao khác nằm ngoài bài kiểm tra này.',
    },
    'rate-limits': {
      title: 'Yêu cầu bị giới hạn. Job vẫn chạy.',
      description:
        'Quota cho phép mỗi tài khoản khởi chạy hai job mỗi giây. Một mili giây trước cửa sổ tiếp theo, bản chuyển báo đã chạm giới hạn nhưng vẫn khởi chạy job.',
      rows: [
        ['Phản hồi ở 999 ms', 'Bị giới hạn', 'Bị giới hạn', 'Bị giới hạn'],
        ['Số job yêu cầu này khởi chạy', '0', '1', '0'],
        ['Số job của mọi yêu cầu', '5', '6', '5'],
      ],
      fix: 'Giữ chỗ quota bằng một thao tác nguyên tử (atomic) trước khi khởi chạy job. Bị từ chối thì dừng lại, và kiểm tra nhật ký worker ở ranh giới cửa sổ.',
      scope: '8 lần thử cho mỗi bản build, gồm các yêu cầu đồng thời, các tài khoản khác nhau và đúng ranh giới cửa sổ.',
    },
    'audit-trail': {
      title: 'Một lần sửa bị từ chối biến mất khỏi audit log.',
      description:
        'Một người dùng chỉ có quyền đọc thử sửa hóa đơn. Lúc đầu, lần từ chối có trong audit log. Sau khi khởi động lại, chỉ bản chuyển bị mất mục này.',
      rows: [
        ['Số mục trước khi khởi động lại', '4', '4', '4'],
        ['Số mục sau khi khởi động lại', '4', '3', '4'],
      ],
      fix: 'Lưu lần từ chối vào nơi lưu trữ bền vững rồi mới báo là đã ghi log. Khởi động lại dịch vụ rồi kiểm tra người thực hiện, quyết định và bản ghi của cả bốn hành động.',
      scope: '4 hành động cho mỗi bản build, gồm các thay đổi được duyệt và bị từ chối, đối chiếu với một sổ ghi độc lập.',
    },
    'release-integrity': {
      title: 'Cùng kích thước tệp, sai bản phát hành.',
      description:
        'Một package của bản phát hành trước lọt vào bản build cho Intel. Kích thước khớp, nhưng SHA-256 khác với kế hoạch phát hành đã được duyệt độc lập.',
      rows: [
        ['Kích thước tệp Intel', '32 B', '32 B', '32 B'],
        ['Digest khớp', 'Có', 'Không', 'Có'],
      ],
      fix: 'Thay package cũ bằng bản build Intel đã duyệt. Kiểm tra lại cả hai tệp theo kế hoạch phát hành đã được xác thực độc lập.',
      scope: '2 tệp package giả lập. Kế hoạch phát hành và danh tính ký cần được kiểm tra riêng.',
    },
  },
  synthetic: 'Ví dụ giả lập',
  observation: 'Quan sát',
  headers: ['Bản gốc', 'Bản Rust', 'Đã sửa'],
  releaseHeaders: ['Đã duyệt', 'Package', 'Đã sửa'],
  fix: 'Cách sửa',
  prompt: 'Xem prompt cho agent',
  copy: 'Sao chép prompt',
  note: 'Các ví dụ này cho thấy kết quả đã ghi lại. Kết quả đạt chỉ nói về những trường hợp bạn đã chạy.',
  button: { copied: 'Đã sao chép', manual: 'Hãy chọn rồi sao chép thủ công' },
}
