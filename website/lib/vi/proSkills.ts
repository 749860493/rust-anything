import type { CATALOG_TEXT } from '../../components/pro/SkillCatalog'

export const catalog: typeof CATALOG_TEXT = {
  title: '{n} skill hỗ trợ chuyển sang Rust',
  intro: 'Chọn một việc rồi bảo coding agent của bạn lấy skill theo tên qua Pro MCP server.',
  categories: 'Danh mục skill',
  install: 'Cách cài một skill',
  runtime:
    'Tám bài kiểm tra đầu tiên dưới đây dùng [CLI build từ mã nguồn (tiếng Anh)](https://github.com/erkamyaman/rust-anything/blob/main/docs/shadow-replay.md).',
  example: 'Ví dụ kiểm thử',
  exampleFor: ': {title}',
  synthetic: 'Ví dụ giả lập',
  groups: {
    review: 'Lập kế hoạch và đánh giá',
    evidence: 'Bằng chứng trước khi phát hành',
    lifecycle: 'Vòng đời ứng dụng',
    data: 'Dịch vụ và dữ liệu',
    interfaces: 'Package, CLI và binding',
    runtime: 'Message và stream',
    recovery: 'Job và khôi phục',
    files: 'Tệp và trạng thái',
    editors: 'Trình soạn thảo, bàn phím và chuột',
    media: 'Xuất media',
  },
  skills: {
    'worth-it': {
      title: 'Có đáng dùng Rust không?',
      description:
        'Đo một lần chạy thật rồi nhận kết luận, khoảng tăng tốc sát thực tế và chi phí token của từng kế hoạch, dựa trên các bản chuyển đã ghi nhận. Chỉ mã tham chiếu, con số và tên package công khai rời khỏi máy bạn.',
    },
    'migration-review': {
      title: 'Lập kế hoạch và đánh giá một lần chuyển đổi',
      description: 'Chọn module đầu tiên, tìm các đầu vào còn thiếu quanh quy tắc nghiệp vụ và chuẩn bị một báo cáo in được.',
    },
    'port-pitfalls': {
      title: 'Kiểm tra hành vi của thư viện',
      description: 'Tìm khác biệt về làm tròn, sắp xếp, độ dài chuỗi và đầu ra JSON trước khi chọn crate Rust.',
    },
    'verify-ownership': {
      title: 'Kiểm tra handle nào thấy được thay đổi',
      description:
        'Sau khi sửa E0382, E0499 hoặc E0502 bằng clone hoặc borrow, kiểm tra handle nào dùng chung cập nhật và handle nào giữ bản sao riêng.',
      example:
        'Cả hai bản Rust đều biên dịch được. Sao chép giá trị làm thay đổi ba lần đọc ở giữa, dù snapshot đầu và cuối vẫn khớp. Dùng chung handle thì khớp cả sáu giai đoạn của ví dụ Python.',
    },
    'fix-diff-mismatches': {
      title: 'Tìm nguyên nhân các trường hợp không khớp',
      description:
        'Nhóm các khác biệt theo nguyên nhân, tìm công thức chuyển sang Rust phù hợp và chạy lại những trường hợp đã làm lộ vấn đề.',
    },
    'verify-backend-execution': {
      title: 'Kiểm tra backend nào đã chạy',
      description:
        'So sánh các lời gọi backend với những gì bên gọi nhận được. Phát hiện fallback âm thầm, việc bị bỏ qua và tác dụng còn thiếu trong các bài kiểm thử vẫn đạt.',
      example:
        'Một bài kiểm thử phím tắt báo thành công. Trace cho thấy nó đã trả về trước khi đăng ký phím, và listener không nhận được gì.',
    },
    'verify-benchmark-evidence': {
      title: 'Kiểm tra lại kết quả benchmark',
      description:
        'Tính lại trung vị từ các mẫu thô, chỉ ra baseline còn thiếu và đối chiếu thời gian, bộ nhớ với giới hạn tuyệt đối và tương đối.',
      example:
        'Năm lần chạy đều mất 99 ms, nhưng bản tóm tắt ghi trung vị là 19 ms. Công cụ kiểm tra bác bỏ bản tóm tắt này. Khi trung vị được sửa cho đúng, nó báo vượt giới hạn 30 ms.',
    },
    'verify-port-coverage': {
      title: 'Kiểm tra lại độ phủ của việc chuyển đổi',
      description:
        'Tính lại phần trăm hoàn thành từ danh sách tính năng và số bài kiểm thử. Xem phần bị loại trừ, việc bị hoãn và bài kiểm thử bị bỏ qua nào nằm ngoài con số đó.',
    },
    'verify-upstream-drift': {
      title: 'Xem lại thay đổi từ upstream',
      description:
        'So sánh hai bản phát hành Git và theo dõi bản chuyển Rust đã xử lý từng thay đổi ra sao. Chỉ ra đường dẫn chưa xử lý và tệp bằng chứng bị thiếu hoặc đã thay đổi.',
    },
    'verify-session-restore': {
      title: 'Khôi phục workspace sau khi khởi động lại',
      description:
        'So sánh các cửa sổ đã lưu với những workspace thật sự mở lại sau khi thoát, đóng cửa sổ hoặc khởi động với một thư mục cụ thể.',
      example:
        'Cả hai dự án đều được lưu đúng. Sau khi thoát, bản chuyển lại mở một cửa sổ trống và trượt một trong tám bài kiểm tra trên bốn kịch bản khởi động lại.',
      source: 'Khôi phục cửa sổ trong VS Code',
    },
    'verify-profile-isolation': {
      title: 'Tách riêng các profile portable',
      description:
        'Kiểm tra bản cài nào đọc và ghi cài đặt cùng trạng thái extension khi bản portable và đường dẫn profile được chỉ định tranh chấp nhau.',
      example:
        'Cả tám snapshot trên đĩa đều có vẻ đúng. Log truy cập cho thấy bản sao thứ hai từng đọc cài đặt extension của bản thứ nhất trong chốc lát.',
      source: 'Chế độ portable của VS Code',
    },
    'verify-idle-work': {
      title: 'Phát hiện quét thư mục khi đang rảnh',
      description:
        'So sánh số lần đọc thư mục lúc rảnh ở dự án nhỏ và dự án lớn. Kiểm tra xem một cache đang yên có còn phản ứng khi có thay đổi không.',
      example:
        'Qua năm tick rảnh, quét lại toàn bộ ở mỗi tick tạo ra 20 lần đọc với bốn thư mục và 320 lần với 64 thư mục. Bản có cache không đọc lần nào khi rảnh và vẫn phát hiện một thay đổi sau đó khi làm mới.',
      source: 'Chu kỳ polling của file watcher trong Rust',
    },
    'verify-child-processes': {
      title: 'Kiểm tra việc dọn dẹp tiến trình con',
      description:
        'Xem trace của các tiến trình để tìm cửa sổ console nháy lên, tiến trình thoát muộn và tiến trình phụ vẫn chạy sau khi thành công, thất bại hoặc bị hủy.',
      example:
        'Cả ba tác vụ đều trả về phản hồi đúng như mong đợi. Một tác vụ làm nháy cửa sổ console, một tác vụ khác để lại tiến trình phụ vẫn chạy 200 ms sau khi hủy. Chỉ một tác vụ đạt.',
      source: 'Hành vi tiến trình con của Node.js',
    },
    'port-web-server': {
      title: 'Chuyển một dịch vụ HTTP',
      description: 'Chuyển từng route một và kiểm tra mã trạng thái, header, tham số truy vấn và phản hồi lỗi.',
    },
    'port-partial-updates': {
      title: 'Kiểm chứng cập nhật một phần',
      description:
        'Đọc bản ghi đã lưu sau một yêu cầu PATCH. Kiểm tra điều gì xảy ra khi một trường bị bỏ qua, bị xóa giá trị hoặc được đặt thành false.',
      example:
        'Tám phản hồi mô phỏng đều trả về 204 ở cả hai bên, nhưng có hai bản ghi không khớp. Phân biệt trường bị thiếu với null được ghi rõ thì cả tám khớp trở lại.',
      source: 'Cách Serde nhận biết một trường có mặt hay không',
    },
    'port-database-layer': {
      title: 'Chuyển phần truy cập cơ sở dữ liệu',
      description: 'Kiểm tra cách Rust xử lý null, kiểu số, thứ tự dòng và kết quả của transaction.',
    },
    'port-erp-reports': {
      title: 'Đối chiếu tệp hóa đơn xuất ra',
      description: 'So sánh từng dòng và định dạng CSV để bắt các lỗi tính tiền tự triệt tiêu nhau trong tổng cuối cùng.',
    },
    'port-cli': {
      title: 'Giữ nguyên hành vi của một CLI',
      description: 'Giữ nguyên nội dung trợ giúp, mã thoát và các luồng đầu ra cho những script phụ thuộc vào chúng.',
    },
    'verify-native-install': {
      title: 'Kiểm tra package npm đã cài',
      description:
        'Xem dependency theo nền tảng và tệp nhị phân. Bạn có thể nạp thử package để biết nó chọn backend nào.',
      example:
        'Trên máy Mac, hai lời gọi thử cho cùng kết quả dù có cài package nền tảng hay không. Ở lần cài không có, package đã âm thầm dùng JavaScript.',
      source: 'Báo cáo về dependency nền tảng của npm',
    },
    'port-python-bindings': {
      title: 'Giữ nguyên hành vi Python',
      description:
        'Kiểm tra extension Rust chấp nhận những lời gọi nào, và thay đổi trên một list dùng chung có còn hiện ra với bên gọi Python không.',
      example:
        'Thêm một phần tử thì cả hai bản đều trả về None, nhưng chỉ bản Python giữ được thay đổi. Trả về một list dùng chung từ Rust đã khôi phục hành vi mong đợi.',
      source: 'Thảo luận của PyO3 về việc sao chép',
    },
    'verify-shadow-replay': {
      title: 'Phát lại một dependency thật đúng một lần',
      description:
        'Kiểm tra từng yêu cầu gửi ra trước khi đưa phản hồi đã ghi cho bản chuyển. Tìm điểm kiểm tra đầu tiên bị lệch.',
      example:
        'Hai prompt giống hệt nhau tạo ra bốn câu trả lời khác nhau qua hai yêu cầu. Khi đổi prompt đầu tiên, việc phát lại dừng trước khi nó nhận được câu trả lời.',
    },
    'verify-sse-framing': {
      title: 'Kiểm tra server-sent events ở mọi điểm cắt byte',
      description:
        'Cắt stream ngay bên trong ký tự UTF-8, ký tự xuống dòng và dấu phân tách sự kiện. Kiểm tra các sự kiện mà bên gọi nhận được.',
      example:
        'Ví dụ cắt một emoji con cua thành hai lần đọc. Giải mã riêng từng chunk làm hỏng sự kiện, ngay cả khi phản hồi HTTP thành công.',
    },
    'verify-retry-budget': {
      title: 'Kiểm tra rate limit và giới hạn thử lại',
      description: 'Dùng đồng hồ ảo để đối chiếu các lần thử lại sau 429 và 503 với thời hạn và giới hạn số lần thử.',
      example: 'Retry-After hai giây đẩy lần thử thứ hai đến 2000 ms. Độ trễ năm giây thì vượt giới hạn ba giây.',
    },
    'verify-cancellation': {
      title: 'Phát hiện việc vẫn chạy sau khi hủy',
      description:
        'Ngắt trước khi gửi, trong lúc backoff và khi yêu cầu đang xử lý. Đếm số task và lần ghi sau khi bên gọi đã rời đi.',
      example: 'Một phản hồi thành công đến muộn ở 700 ms. Bên gọi đã hủy thì không được để lại task hay commit nào.',
    },
    'verify-schema-evolution': {
      title: 'Giữ các trường do client mới hơn thêm vào',
      description:
        'Cho các trường lạ, null và giá trị enum mới đi qua một relay có kiểu tĩnh rồi quay về. Từ chối các ID bắt buộc sai định dạng.',
      example: 'Một relay chỉ sao chép các trường nó biết sẽ làm mất một object lồng bên trong, dù vẫn trả về đúng ID.',
    },
    'verify-credential-scope': {
      title: 'Giữ thông tin xác thực trong đúng origin',
      description:
        'Kiểm tra chuỗi xác thực giả lập khi chuyển hướng trong cùng origin, đổi host, đổi cổng và với một client thứ hai.',
      example: 'Theo chính sách này, chuyển hướng sang một cổng khác trên cùng host phải bỏ chuỗi xác thực của client thứ nhất.',
    },
    'verify-stream-memory': {
      title: 'Đo bộ nhớ khi stream lớn dần',
      description:
        'Tăng stream từ 256 KiB lên 32 MiB. Theo dõi mức cấp phát cao nhất, số byte đã đọc và các buffer chưa được giải phóng.',
      example: 'Ví dụ cố tình giữ lại mọi chunk 4 KiB. Nó có thể giao đủ mọi byte mà vẫn vượt giới hạn 256 KiB.',
    },
    'verify-http-platforms': {
      title: 'So sánh hành vi HTTP trên ba hệ điều hành',
      description:
        'Chạy cùng các byte phản hồi trên Linux, macOS và Windows. Kiểm tra việc giải mã chunk, body bị cắt cụt và tra cứu header.',
      example:
        'Harness từ chối một body khai báo bốn byte nhưng chỉ nhận được hai. Nó yêu cầu bản ghi riêng từ cả ba hệ điều hành.',
    },
    'port-protobuf-relay': {
      title: 'Giữ các trường Protobuf mới hơn',
      description:
        'Gửi một message mới hơn qua một relay cũ hơn. Kiểm tra những gì còn lại khi relay chuyển tiếp hoặc sửa message.',
      example:
        'Relay Rust đầu tiên chỉ giữ được các trường đã chọn trong 2 trên 8 trường hợp. Bản sửa đạt cả 8. Chỉ 4 đầu ra khớp chính xác từng byte với Python. Message có chữ ký có thể cần một bài kiểm tra byte riêng.',
      source: 'Trường không xác định trong Protobuf',
    },
    'verify-message-streams': {
      title: 'Kiểm tra khi nào lưu câu trả lời dạng stream là an toàn',
      description: 'So sánh những gì đã hiện trên màn hình, cách stream kết thúc và các message đã được lưu.',
      example:
        'Một client lưu ngay tại message_stop đạt 6 trên 7 trường hợp offline. Nó bỏ sót một lỗi quá tải đến muộn. Đọc đến hết stream với mock của Anthropic Rust SDK thì đạt cả 7.',
      source: 'Anthropic Rust SDK',
    },
    'verify-client-recovery': {
      title: 'Phát hiện yêu cầu lặp cho cùng một trang và ID lỗi đã cũ',
      description:
        'Tạm dừng một yêu cầu trang, cho chạy tiếp và đếm mọi lần fetch. Kiểm tra ID lỗi cuối cùng sau khi thử lại và tìm secret giả lập trong thông tin chẩn đoán.',
      example:
        'Bản demo offline trả về đủ năm mục theo đúng thứ tự, nhưng gửi yêu cầu trang thứ hai đến hai lần. Nó đạt 4 trên 5 trường hợp. Dùng lại yêu cầu đang chờ thì đạt cả 5.',
    },
    'verify-agent-effects': {
      title: 'Phát hiện lời gọi tool bị lặp',
      description:
        'Kiểm thử tham số chưa đầy đủ, việc hủy và việc thử lại với một bên nhận offline. Đếm cả số yêu cầu lẫn số đơn hàng đã lưu.',
      example:
        'Bên nhận đã lưu một đơn trà nhưng phản hồi bị mất. Thử lại với key mới thì đơn bị lưu hai lần. Client đạt 9 trên 12 trường hợp. Dùng lại key cũ, với bên nhận bắt buộc kiểm tra key, thì đạt cả 12.',
    },
    'verify-stream-boundaries': {
      title: 'Kiểm tra văn bản dạng stream',
      description: 'Cắt luồng byte ở nhiều vị trí để bắt ký tự UTF-8 bị hỏng và ký tự xuống dòng bị đứt đôi.',
      example:
        'Ba cách cắt khác nhau bên trong một emoji đều làm hỏng văn bản. Giữ các byte chưa trọn vẹn cho lần đọc sau đã sửa được cả ba. Reader đã sửa đạt cả 17 cách chúng tôi cắt hoặc gửi đầu vào.',
      source: 'Báo cáo về streaming của GitHub Actions',
    },
    'port-async-writes': {
      title: 'Tiếp tục lần ghi bị ngắt',
      description:
        'Ngắt một lần ghi của Tokio ở từng ranh giới byte và kiểm tra xem trên cùng stream có byte nào bị mất hoặc bị lặp không.',
      example:
        'Chúng tôi ngắt một lần ghi năm byte ở lần lượt bốn vị trí. Ghi lại từ đầu thì lần nào cũng lặp byte. Chỉ gửi các byte còn lại thì đạt cả bốn.',
      source: 'Hành vi khi hủy của Tokio',
    },
    'verify-json-ids': {
      title: 'Giữ các ID lớn trong JSON không bị trùng',
      description:
        'Theo dõi ID từ phản hồi của Rust đến khi JavaScript parse xong. Kiểm tra chữ số bị mất, kiểu bị đổi và ID bị trùng.',
      example:
        'Rust gửi ba số nguyên liên tiếp bắt đầu từ 9,007,199,254,740,991. JavaScript chỉ đọc ra hai giá trị khác nhau. Khi hai bên thống nhất dùng chuỗi thập phân, cả ba ID đều giữ nguyên.',
      source: 'Số nguyên an toàn trong JavaScript',
    },
    'verify-job-retries': {
      title: 'Phát hiện job gửi hoặc ghi trùng',
      description:
        'Phát lại các job bị ngắt trong môi trường kiểm thử. Kiểm tra lần thử lại đã tác động gì đến bên nhận, kể cả khi job hoàn thành.',
      example:
        'Tám job hoàn thành, nhưng một dịch vụ thông báo mô phỏng ghi nhận mười lần gửi. Dùng lại một key cố định cho mỗi job giúp dịch vụ loại được hai lần gửi trùng.',
      source: 'Hướng dẫn thử lại của BullMQ',
    },
    'verify-kafka-recovery': {
      title: 'Kiểm tra khởi động lại Kafka có an toàn không',
      description:
        'So sánh offset đã commit với phần việc đã xong ở từng partition. Tìm các message mà consumer có thể bỏ sót sau khi crash.',
      example:
        'Message 11 xong trước message 10. Nếu commit offset 12 lúc đó, khởi động lại sẽ bỏ qua message 10. Chờ đến khi cả hai lần ghi đều bền vững thì trace không còn lỗ hổng này.',
      source: 'Commit của consumer Kafka trong Rust',
    },
    'port-daily-schedules': {
      title: 'Giữ job hằng ngày chạy theo giờ địa phương',
      description:
        'So sánh lịch chạy của cả một năm, kể cả những ngày có một giờ địa phương xuất hiện hai lần hoặc biến mất.',
      example:
        'Trong mô phỏng năm 2026 của chúng tôi, một job lúc 9 giờ sáng ở New York chạy lệch một giờ vào hai ngày. Dùng ngày theo lịch thay cho khoảng 24 giờ thì khớp cả 365 ngày.',
      source: 'Phép tính ngày tháng của Chrono',
    },
    'verify-file-identity': {
      title: 'Không nhầm lẫn các tệp khác nhau',
      description:
        'Phát lại các lần mở tệp và cập nhật của watcher đã ghi. Kiểm tra cache có theo đúng quy tắc phân biệt chữ hoa, chữ thường của ổ đĩa không.',
      example: 'Lib.rs và lib.rs có nội dung khác nhau. Mở tệp nào trước thì cache trả nội dung của tệp đó cho cả hai tên.',
    },
    'verify-save-outcomes': {
      title: 'Bảo vệ nội dung đang sửa trong lúc lưu',
      description:
        'Kiểm tra phản hồi của lần lưu, dấu báo chưa lưu và các byte khi mở lại tệp, nếu người dùng vẫn gõ trong lúc ghi bất đồng bộ.',
      example:
        'Một lần lưu cũ đánh dấu nội dung mới hơn là đã lưu. Kể cả sau lần lưu thứ hai, mở lại tệp vẫn thấy nội dung cũ. Bản sửa đạt cả 22 điểm kiểm tra.',
    },
    'verify-state-upgrades': {
      title: 'Khôi phục lần nâng cấp bị ngắt',
      description:
        'Kiểm tra bản nháp và cài đặt có còn nguyên khi ID thay đổi trên hai nơi lưu trữ, kể cả khi ghi dở dang, xung đột và khởi động lại.',
      example:
        'Một lần nâng cấp bị ngắt đã xóa bản nháp cũ trước khi ghi xong bản mới. Bài kiểm thử khôi phục kiểm tra cả hai bản ghi sau khi bị ngắt, sau khi thử lại và sau khi chạy thêm một lần.',
    },
    'verify-editor-behavior': {
      title: 'So sánh thao tác đã ghi trong trình soạn thảo',
      description:
        'Phát lại offline trace của cả hai trình soạn thảo. Chỉ ra chỉnh sửa khác nhau, timeout và kết quả rỗng ở nơi provider phải trả về dữ liệu.',
      example:
        'Cả hai trình soạn thảo đều báo sửa và lưu thành công. Với cùng vùng chọn, một bên thay emoji bằng X, còn bên kia giữ emoji và thêm X vào sau.',
    },
    'verify-extension-contracts': {
      title: 'So sánh các extension đi kèm',
      description:
        'Trước khi kiểm thử hành vi thật, xem các manifest đã đóng gói để tìm extension bị thiếu và lệnh, phím tắt theo nền tảng, cài đặt mặc định đã thay đổi.',
      example:
        'Cả hai bản build khai báo cùng một lệnh. Điều kiện để bật lệnh và để hiện nó trong command palette đã thay đổi.',
      source: 'Khai báo lệnh trong VS Code',
    },
    'verify-command-routing': {
      title: 'Theo dõi một phím bấm đi qua plugin',
      description:
        'Theo dõi focus, lệnh ghi đè và việc chuyển cho handler mặc định. Phát hiện chỉnh sửa bị mất hoặc bị lặp và handler vẫn hoạt động sau khi đã gỡ.',
      example:
        'Mọi ô văn bản cuối cùng đều có đúng nội dung mong đợi. Một trong chín bước làm lộ ra một handler đã gỡ nhưng vẫn nhận đầu vào.',
    },
    'verify-stale-results': {
      title: 'Phát hiện kết quả tìm kiếm đã cũ',
      description:
        'Xem từng cập nhật khi các yêu cầu bất đồng bộ hoàn thành không theo thứ tự. Nhận ra kết quả đến muộn, lỗi và bước dọn dẹp ảnh hưởng đến yêu cầu mới hơn.',
      example:
        'Cả tám kịch bản đều kết thúc ở kết quả đúng. Một listener đã nhận thoáng qua một kết quả cũ trước khi kết quả đúng trả về.',
    },
    'verify-input-units': {
      title: 'Kiểm tra cuộn và thu phóng',
      description:
        'So sánh đầu vào từ con lăn và theo pixel trên các tỷ lệ hiển thị. Kiểm tra vị trí cuộn và mức thu phóng cuối cùng theo chính sách đã chọn.',
      example:
        'Cả 96 đầu vào đều được giải mã đúng. Theo chính sách đã chọn, 16 vị trí cuộn và 16 mức thu phóng vẫn khác nhau.',
    },
    'verify-audio-cuts': {
      title: 'Định vị khác biệt âm thanh tại điểm cắt',
      description: 'Tìm frame PCM và kênh đầu tiên bị thay đổi sau khi tua, cắt hoặc resample.',
    },
    'verify-frame-reuse': {
      title: 'Kiểm tra khung hình video trong cache',
      description: 'So sánh pixel, độ trong suốt và thời điểm hiển thị để bắt lớp phủ đã cũ hoặc đoạn giữ hình bị thiếu.',
    },
    'verify-keyframe-seeks': {
      title: 'Kiểm tra việc tua đến keyframe',
      description:
        'So sánh chỉ mục tua của MP4 hoặc MOV với timestamp của packet để tìm keyframe bị thiếu hoặc điểm chỉnh sửa bị lệch.',
    },
    'verify-parallel-exports': {
      title: 'So sánh xuất tuần tự và song song',
      description: 'Tìm khung hình bị thiếu, bị lặp và lớp phủ đã cũ ở chỗ các worker ghép đầu ra.',
    },
    'verify-thumbnail-refresh': {
      title: 'Kiểm tra việc làm mới thumbnail',
      description: 'Phát hiện bản xem trước trong cache hiện lại sau khi ảnh đã bị ẩn, bị che hoặc bị xóa.',
    },
    'verify-track-selection': {
      title: 'Kiểm tra các track đã chọn',
      description: 'Xác nhận decoder nào đã chạy và tệp nào đã được xuất khi người dùng không chọn một track.',
    },
  },
}
