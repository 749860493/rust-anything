export const STEPS = [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 15, 20, 30, 50, 100]

export const wholeRun = (share: number, speed: number) => 100 / (100 - share + share / speed)

export const times = (n: number) => `${n.toFixed(n < 10 ? 2 : 1)}×`

const en = {
  name: 'Speedup calculator',
  share: 'Time spent in the part you would port',
  speed: 'How much faster that part gets in Rust',
  measured: 'Measured in real ports:',
  ports: [
    ['Fuse.js search', 5.3],
    ['humanize', 2.1],
    ['vercel/ms', 0.56],
  ],
  result: 'The whole run gets {whole} faster.',
  slower: 'The whole run gets slower: {whole}.',
  seconds: '100 seconds of work take {after}.',
  limit: 'With this share, no port can get past {limit}, because the other {rest}% stays as it is.',
  noLimit: 'Nothing else is left to slow it down.',
  before: 'Before',
  after: 'After',
  partKey: 'The part you port',
  restKey: 'Everything else',
  next: 'Measure the first number [for free with one command](/docs/concepts/worth-it). For the second one, [Pro gives a realistic range](/pro#sample-answer) from recorded ports, with the token cost.',
  copy: 'Copy link to this result',
  copied: 'Link copied',
  failed: 'Copy the address of this page instead',
}

const zh: typeof en = {
  name: '加速比计算器',
  share: '打算移植的部分占用的时间',
  speed: '这部分改用 Rust 后快多少',
  measured: '真实移植的测量结果：',
  ports: [
    ['Fuse.js 搜索', 5.3],
    ['humanize', 2.1],
    ['vercel/ms', 0.56],
  ],
  result: '整次运行提速到 {whole}。',
  slower: '整次运行反而变慢：{whole}。',
  seconds: '原本 100 秒的工作，现在需要 {after} 秒。',
  limit: '在这个占比下，任何移植都无法超过 {limit}，因为其余 {rest}% 的时间保持不变。',
  noLimit: '没有其他部分会拖慢它。',
  before: '移植前',
  after: '移植后',
  partKey: '移植的部分',
  restKey: '其余部分',
  next: '第一个数字可以[用一条命令免费测量](/docs/concepts/worth-it)。第二个数字，[Pro 会根据有记录的移植给出切合实际的范围](/pro#sample-answer)，并附上 token 成本。',
  copy: '复制这个结果的链接',
  copied: '链接已复制',
  failed: '请直接复制本页地址',
}

export const CALCULATOR = { en, zh }
