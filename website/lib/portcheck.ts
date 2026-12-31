export const LANGUAGES = {
  js: 'JavaScript or TypeScript',
  python: 'Python',
  java: 'Java',
  csharp: 'C#',
  go: 'Go',
  php: 'PHP',
  ruby: 'Ruby',
} as const
export type Language = keyof typeof LANGUAGES

export const SHORT: Record<Language, string> = { ...LANGUAGES, js: 'JavaScript' }

type Side = [code: string, answer: string]
export type Rule = {
  lang: Language
  find: RegExp
  old: Side
  rust: Side
  why: string
  at: string
  operator?: true
  skip?: RegExp
}

const NONE = /(?:\blen\([^()\n]*\)|\.(?:length|size|Length)(?:\(\))?)\s*(?:===?|!==?|>)\s*0\b|!\s*[\w$.]+\.length\b(?!\s*[<>=])/
const FORMAT = /["'][^"'\n]*%[-+ #0-9.]*[sdifgrx]|\b(?:format|fmt|template|msg|message)\s*%/

const ERROR = 'an error'
const STOPS = 'stops the program'

const LEN = { at: 'text', skip: NONE, rust: ['"é".len()', '2'] as Side }
const EMOJI = { at: 'text', skip: NONE, rust: ['"😀".len()', '4'] as Side }
const CUT = { at: 'text', rust: ['&"naïve"[0..3]', STOPS] as Side }
const DIGIT = { at: 'regular-expressions', rust: ['Regex::new(r"^\\d$")?.is_match("٣")', 'true'] as Side, why: 'Rust counts the digits of every script. Write [0-9] for 0 to 9 only.' }
const END = { at: 'regular-expressions', rust: ['Regex::new(r"^a$")?.is_match("a\\n")', 'false'] as Side, why: 'Here $ also stands before a last line end, in Rust only at the very end. Write \\n?$ to keep that.' }
const FLOOR = { operator: true as const, at: 'rounding-and-division', rust: ['-7 / 2', '-3'] as Side, why: 'Rust cuts toward zero. div_euclid goes down like the original when the divisor is positive.' }
const MODULO = { operator: true as const, skip: FORMAT, at: 'rounding-and-division', rust: ['-7 % 3', '-1'] as Side, why: 'In Rust the sign comes from the first number. rem_euclid gives the original\'s answer when the divisor is positive.' }
const TWO_PLACES = { at: 'rounding-and-division', rust: ['format!("{:.2}", 0.125)', '0.12'] as Side }
const AS_PRINTED = { at: 'rounding-and-division', rust: ['format!("{:.2}", 1.005)', '1.00'] as Side, why: 'The original rounds the number you see, Rust the stored one, and that is a little less than 1.005.' }
const AS_PRINTED_NUMBER = { ...AS_PRINTED, rust: ['(1.005_f64 * 100.0).round() / 100.0', '1'] as Side }
const EMPTY = { at: 'text', rust: ['"abc".split("").count()', '5'] as Side, why: 'Rust adds an empty piece at both ends. chars() gives one piece per character.' }
const SPACE = { at: 'text', rust: ['"\\u{a0}a".trim().chars().count()', '1'] as Side, why: 'Rust also removes the no-break space that web pages and Word like to use.' }
const UPPER = { at: 'text', rust: ['"ß".to_uppercase()', 'SS'] as Side, why: 'The text can get longer in Rust.' }
const ORDER = { at: 'json', rust: ['to_string(&from_str::<Value>(r#"{"b":1,"a":2}"#)?)?', '{"a":2,"b":1}'] as Side, why: 'serde_json sorts the keys. Its preserve_order feature keeps them as they came.' }
const ACCENT = { at: 'json', rust: ['serde_json::to_string("é")?', '"é"'] as Side, why: 'Both are right, but they are not the same bytes. A signature or a hash over the text changes.' }
const WHOLE = { at: 'json', rust: ['serde_json::to_string(&1.0)?', '1.0'] as Side, why: 'A price that is a whole number gets a ".0" in Rust.' }
const PREFIX = { at: 'numbers-from-text', rust: ['"12abc".parse::<i64>()', ERROR] as Side, why: 'Rust wants the whole text to be a number.' }
const BLANKS = { at: 'numbers-from-text', rust: ['" 42 ".parse::<i64>()', ERROR] as Side, why: 'Rust does not skip spaces. Call trim() first.' }

export const RULES: Rule[] = [
  { lang: 'js', find: /\.toFixed\(/, old: ['(0.125).toFixed(2)', '0.13'], ...TWO_PLACES, why: 'JavaScript moves a half up, Rust goes to the even digit.' },
  { lang: 'js', find: /\bMath\.round\(/, old: ['Math.round(-2.5)', '-2'], rust: ['(-2.5_f64).round()', '-3'], why: 'JavaScript moves a half up, Rust moves it away from zero.', at: 'rounding-and-division' },
  { lang: 'js', find: /\bIntl\.NumberFormat\(|\.toLocaleString\(/, old: ['(1.005).toLocaleString("en-US", { maximumFractionDigits: 2 })', '1.01'], ...AS_PRINTED, why: 'Only for numbers: JavaScript rounds the number you see, Rust the stored one, and that is a little less than 1.005.' },
  { lang: 'js', find: /\.length\b/, old: ['"😀".length', '2'], ...EMOJI, why: 'Only for text: Rust counts bytes. encode_utf16().count() counts like JavaScript.' },
  { lang: 'js', find: /\.(?:slice|substring|substr)\(/, old: ['"naïve".slice(0, 3)', 'naï'], ...CUT, why: 'Only for text: Rust cuts bytes and stops inside a letter. s.get(0..3) gives None instead.' },
  { lang: 'js', find: /\.sort\(\s*\)/, old: ['[10, 9, 1].sort()', '1,10,9'], rust: ['v.sort()', '1,9,10'], why: 'Without a function, JavaScript sorts numbers as text.', at: 'sorting' },
  { lang: 'js', find: /\bparse(?:Int|Float)\(/, old: ['parseInt("12abc")', '12'], ...PREFIX },
  { lang: 'js', find: /\bNumber\(|(?:[=(,?:]|return)\s*\+(?=[A-Za-z_$])/, old: ['Number("")', '0'], rust: ['"".parse::<f64>()', ERROR], why: 'An empty field is 0 in JavaScript and an error in Rust.', at: 'numbers-from-text' },
  { lang: 'js', find: /\.replace\(\s*['"`]/, old: ['"a-b-c".replace("-", "+")', 'a+b-c'], rust: ['"a-b-c".replace("-", "+")', 'a+b+c'], why: 'JavaScript replaces only the first one. replacen("-", "+", 1) does that in Rust.', at: 'text' },
  { lang: 'js', find: /\.split\(\s*(?:''|""|``)\s*\)/, old: ['"abc".split("").length', '3'], ...EMPTY },
  { lang: 'js', find: /\.trim(?:Start|End)?\(\s*\)/, old: ['"\\uFEFFa".trim().length', '1'], rust: ['"\\u{feff}a".trim().chars().count()', '2'], why: 'JavaScript also removes the byte order mark that some files start with.', at: 'text' },
  { lang: 'js', find: /\bJSON\.stringify\(/, old: ['JSON.stringify(1.0)', '1'], ...WHOLE },
  { lang: 'js', find: /\bJSON\.parse\(/, old: ['JSON.stringify(JSON.parse(\'{"b":1,"a":2}\'))', '{"b":1,"a":2}'], ...ORDER },
  { lang: 'js', find: /\bString\(|\.toString\(\s*\)/, old: ['String(1e21)', '1e+21'], rust: ['1e21.to_string()', '1000000000000000000000'], why: 'Rust writes very large and very small numbers in full.', at: 'numbers-as-text' },
  { lang: 'js', find: /\/(?![/*\s])(?:[^/\\\n]|\\.)*\\[dw](?:[^/\\\n]|\\.)*\/[a-z]*|\bRegExp\([^\n]*\\[dw]/, old: ['/^\\d$/.test("٣")', 'false'], ...DIGIT },

  { lang: 'python', find: /\bround\(/, old: ['round(2.5)', '2'], rust: ['2.5_f64.round()', '3'], why: 'Python goes to the even number. round_ties_even() does the same.', at: 'rounding-and-division' },
  { lang: 'python', find: /[\w)\]]\s*\/\/=?\s*[\w(]/, old: ['-7 // 2', '-4'], ...FLOOR },
  { lang: 'python', find: /[\w)\]]\s*%=?\s*[\w(]/, old: ['-7 % 3', '2'], ...MODULO },
  { lang: 'python', find: /\blen\(/, old: ['len("é")', '1'], ...LEN, why: 'Only for text: Rust counts bytes. chars().count() counts like Python.' },
  { lang: 'python', find: /[\w)\]"']\[[^\][\n]*:[^\][\n]*\]/, old: ['"naïve"[0:3]', 'naï'], ...CUT, why: 'Only for text: Rust cuts bytes and stops inside a letter. s.get(0..3) gives None instead.' },
  { lang: 'python', find: /\bstr\(|\bf(?:"[^"\n]*\{|'[^'\n]*\{)/, old: ['str(1.0)', '1.0'], rust: ['1.0.to_string()', '1'], why: 'Rust drops the ".0". format!("{:?}") keeps it.', at: 'numbers-as-text' },
  { lang: 'python', find: /\b(?:int|float)\(/, old: ['int(" 42 ")', '42'], ...BLANKS },
  { lang: 'python', find: /\bjson\.dumps?\(/, old: ['json.dumps({"a": "é"})', '{"a": "\\u00e9"}'], rust: ['json!({"a": "é"}).to_string()', '{"a":"é"}'], why: 'Python adds a space and writes é as a code. A signature or a hash over the text changes.', at: 'json' },
  { lang: 'python', find: /\bjson\.loads?\(/, old: ['json.dumps(json.loads(\'{"b":1,"a":2}\'))', '{"b": 1, "a": 2}'], ...ORDER },
  { lang: 'python', find: /\bre\.\w+\([^\n]*\$["']/, old: ['bool(re.search(r"^a$", "a\\n"))', 'True'], ...END },
  { lang: 'python', find: /[\w)\]]\s*\*\*\s*[\w(]|\bpow\(|\bfactorial\(/, old: ['9223372036854775807 + 1', '9223372036854775808'], rust: ['i64::MAX + 1', 'stops in a debug build, -9223372036854775808 in a release build'], operator: true, why: 'Python numbers grow without end. checked_add notices the limit in Rust.', at: 'very-large-numbers' },
  { lang: 'python', find: /[\w)\]]\s*(?<!\/)\/(?!\/)=?\s*[A-Za-z_(]/, old: ['1.0 / 0.0', 'ZeroDivisionError'], rust: ['1.0 / 0.0', 'inf'], operator: true, why: 'Python stops at a division by zero, Rust goes on with inf or NaN.', at: 'dividing-by-zero' },

  { lang: 'java', find: /\bMath\.round\(/, old: ['Math.round(-2.5)', '-2'], rust: ['(-2.5_f64).round()', '-3'], why: 'Java moves a half up, Rust moves it away from zero.', at: 'rounding-and-division' },
  { lang: 'java', find: /%[\d,]*\.\d+f/, old: ['String.format("%.2f", 1.005)', '1.01'], ...AS_PRINTED },
  { lang: 'java', find: /\.length\(\s*\)/, old: ['"😀".length()', '2'], ...EMOJI, why: 'Rust counts bytes. encode_utf16().count() counts like Java.' },
  { lang: 'java', find: /\.substring\(/, old: ['"naïve".substring(0, 3)', 'naï'], ...CUT, why: 'Rust cuts bytes and stops inside a letter. s.get(0..3) gives None instead.' },
  { lang: 'java', find: /\.trim\(\s*\)/, old: ['"\\u00a0a".trim().length()', '2'], ...SPACE },
  { lang: 'java', find: /\.split\(\s*""\s*\)/, old: ['"abc".split("").length', '3'], ...EMPTY },
  { lang: 'java', find: /\b(?:Double|Float)\.toString\(|\bString\.valueOf\(/, old: ['String.valueOf(1e21)', '1.0E21'], rust: ['1e21.to_string()', '1000000000000000000000'], why: 'Rust writes very large and very small numbers in full, and 1.0 as 1.', at: 'numbers-as-text' },
  { lang: 'java', find: /"[^"\n]*\\\\[dw][^"\n]*"/, old: ['"٣".matches("\\\\d")', 'false'], ...DIGIT },
  { lang: 'java', find: /\bPattern\.compile\([^\n]*\$"/, old: ['Pattern.compile("^a$").matcher("a\\n").find()', 'true'], ...END },

  { lang: 'csharp', find: /\bMath\.Round\(/, old: ['Math.Round(2.5)', '2'], rust: ['2.5_f64.round()', '3'], why: 'C# goes to the even number. round_ties_even() does the same.', at: 'rounding-and-division' },
  { lang: 'csharp', find: /"[#0,]*\.[0#]+"|\{[^{}\n]*:[#0,]*\.[0#]+\}/, old: ['1.005.ToString("0.00")', '1.01'], ...AS_PRINTED },
  { lang: 'csharp', find: /\.Length\b/, old: ['"😀".Length', '2'], ...EMOJI, why: 'Only for text: Rust counts bytes. encode_utf16().count() counts like C#.' },
  { lang: 'csharp', find: /\.Substring\(/, old: ['"naïve".Substring(0, 3)', 'naï'], ...CUT, why: 'Rust cuts bytes and stops inside a letter. s.get(0..3) gives None instead.' },
  { lang: 'csharp', find: /\.ToUpper(?:Invariant)?\(\s*\)/, old: ['"ß".ToUpperInvariant()', 'ß'], ...UPPER },
  { lang: 'csharp', find: /\.Sort\(|\.OrderBy\(/, old: ['new[] {"b","a","B","A"}.Order()', 'a,A,b,B'], rust: ['v.sort()', 'A,B,a,b'], why: 'Only for text: C# sorts by the rules of a language, Rust by character code.', at: 'sorting' },
  { lang: 'csharp', find: /\b(?:int|long|double|decimal|float)\.(?:Try)?Parse\(/, old: ['int.Parse(" 42 ")', '42'], ...BLANKS },
  { lang: 'csharp', find: /\bJsonSerializer\.Serialize\(/, old: ['JsonSerializer.Serialize("é")', '"\\u00E9"'], ...ACCENT },
  { lang: 'csharp', find: /\bRegex\b[^\n]*\$"/, old: ['Regex.IsMatch("a\\n", "^a$")', 'True'], ...END },

  { lang: 'go', find: /\bstrings\.ToUpper\(/, old: ['strings.ToUpper("ß")', 'ß'], ...UPPER },
  { lang: 'go', find: /\bstrconv\.FormatFloat\(|\bfmt\.S?print(?:ln)?\(/i, old: ['fmt.Sprint(1e21)', '1e+21'], rust: ['1e21.to_string()', '1000000000000000000000'], why: 'Rust writes very large and very small numbers in full.', at: 'numbers-as-text' },
  { lang: 'go', find: /\bjson\.(?:Marshal(?:Indent)?|NewEncoder)\(/, old: ['json.Marshal("<")', '"\\u003c"'], rust: ['serde_json::to_string("<")?', '"<"'], why: 'Go writes <, > and & as codes. A signature or a hash over the text changes.', at: 'json' },
  { lang: 'go', find: /\bstrings\.Split\([^\n]*,\s*""\s*\)/, old: ['len(strings.Split("abc", ""))', '3'], ...EMPTY },
  { lang: 'go', find: /\bregexp\.\w+\([^\n]*\\[dw]/, old: ['regexp.MustCompile(`^\\d$`).MatchString("٣")', 'false'], ...DIGIT },

  { lang: 'php', find: /\bnumber_format\(/, old: ['number_format(1.005, 2)', '1.01'], ...AS_PRINTED },
  { lang: 'php', find: /(?<![\w>:$])round\((?:[^()\n]|\((?:[^()\n]|\([^()\n]*\))*\))*,/, old: ['round(1.005, 2)', '1.01'], ...AS_PRINTED_NUMBER },
  { lang: 'php', find: /\(int\)|\bintval\(/, old: ['(int) "12abc"', '12'], ...PREFIX },
  { lang: 'php', find: /\bsubstr\(/, old: ['substr("hello", 1, 99)', 'ello'], rust: ['&"hello"[1..100]', STOPS], why: 'PHP takes what is there. s.get(1..100) gives None instead of stopping.', at: 'text' },
  { lang: 'php', find: /(?<![\w>:])trim\(/, old: ['strlen(trim("\\u{a0}a"))', '3'], rust: ['"\\u{a0}a".trim().len()', '1'], why: SPACE.why, at: 'text' },
  { lang: 'php', find: /\bstrtoupper\(/, old: ['strtoupper("ß")', 'ß'], ...UPPER },
  { lang: 'php', find: /\bjson_encode\(/, old: ['json_encode("a/é")', '"a\\/\\u00e9"'], rust: ['serde_json::to_string("a/é")?', '"a/é"'], why: 'PHP writes / and é as codes. A signature or a hash over the text changes.', at: 'json' },
  { lang: 'php', find: /\bjson_decode\(/, old: ['json_encode(json_decode(\'{"b":1,"a":2}\'))', '{"b":1,"a":2}'], ...ORDER },
  { lang: 'php', find: /\bpreg_\w+\([^\n]*\\[dw]/, old: ['preg_match("/^\\d$/", "٣")', '0'], ...DIGIT },
  { lang: 'php', find: /\bpreg_\w+\([^\n]*\$[/~#]/, old: ['preg_match("/^a$/", "a\\n")', '1'], ...END },

  { lang: 'ruby', find: /[\w)\]]\s\/\s[\w(]|\.div\(/, old: ['-7 / 2', '-4'], ...FLOOR },
  { lang: 'ruby', find: /[\w)\]]\s*%\s*[\w(](?!\S*[[({]\s*['"])/, old: ['-7 % 3', '2'], ...MODULO },
  { lang: 'ruby', find: /\.round\(\s*(?!half\b)\w/, old: ['1.005.round(2)', '1.01'], ...AS_PRINTED_NUMBER },
  { lang: 'ruby', find: /\.(?:length|size)\b/, old: ['"é".length', '1'], ...LEN, why: 'Only for text: Rust counts bytes. chars().count() counts like Ruby.' },
  { lang: 'ruby', find: /[\w)\]"']\[[^\][\n]*(?:\.\.|\d\s*,)[^\][\n]*\]|\.slice\(/, old: ['"naïve"[0, 3]', 'naï'], ...CUT, why: 'Only for text: Rust cuts bytes and stops inside a letter. s.get(0..3) gives None instead.' },
  { lang: 'ruby', find: /\.to_[if]\b/, old: ['"12abc".to_i', '12'], ...PREFIX },
  { lang: 'ruby', find: /\.to_s\b|"[^"\n]*#\{/, old: ['1.0.to_s', '1.0'], rust: ['1.0.to_string()', '1'], why: 'Rust drops the ".0". format!("{:?}") keeps it.', at: 'numbers-as-text' },
  { lang: 'ruby', find: /\.strip\b/, old: ['"\\u00a0a".strip.length', '2'], ...SPACE },
  { lang: 'ruby', find: /\.split\(\s*(?:''|"")\s*\)/, old: ['"abc".split("").length', '3'], ...EMPTY },
  { lang: 'ruby', find: /\/(?![\s/])(?:[^/\\\n]|\\.)*\\[dw](?:[^/\\\n]|\\.)*\/[a-z]*/, old: ['"٣".match?(/^\\d$/)', 'false'], ...DIGIT },
  { lang: 'ruby', find: /\/(?![\s/])(?:[^/\\\n]|\\.)*\$\/[a-z]*/, old: ['"a\\n".match?(/^a$/)', 'true'], ...END },
  { lang: 'ruby', find: /\bJSON\.parse\(/, old: ['JSON.generate(JSON.parse(\'{"b":1,"a":2}\'))', '{"b":1,"a":2}'], ...ORDER },
]

const COMMENTS: Record<Language, RegExp> = {
  js: /\/\*[\s\S]*?\*\/|(?<![:'"`\\])\/\/[^\n]*/g,
  java: /\/\*[\s\S]*?\*\/|(?<![:"])\/\/[^\n]*/g,
  csharp: /\/\*[\s\S]*?\*\/|(?<![:"])\/\/[^\n]*/g,
  go: /\/\*[\s\S]*?\*\/|(?<![:"`])\/\/[^\n]*/g,
  php: /\/\*[\s\S]*?\*\/|(?<![:"'])\/\/[^\n]*|(?<=^|\s)#(?!\[)[^\n]*/g,
  python: /(?<![fF])("{3}|'{3})[\s\S]*?\1|(?<=^|\s)#[^\n]*/g,
  ruby: /(?<=^|\s)#(?!\{)[^\n]*/g,
}

export type Finding = { lines: { line: number; code: string }[]; rules: Rule[] }

export const marked = (found: Finding[]) => new Set(found.flatMap(({ lines }) => lines.map(({ line }) => line))).size

export function check(code: string, lang: Language): Finding[] {
  const lines = code.split('\n')
  const bare = code
    .replace(COMMENTS[lang], (text) => text.replace(/[^\n]/g, ' '))
    .split('\n')
    .map((line) => {
      const text = line.slice(0, 2000)
      return { text, outside: text.replace(/(["'])(?:\\.|(?!\1)[^\\])*\1/g, (quoted) => quoted[0] + ' '.repeat(quoted.length - 2) + quoted[0]) }
    })
  const groups = new Map<string, Finding>()
  for (const rule of RULES.filter((rule) => rule.lang === lang)) {
    const found = bare.flatMap(({ text, outside }, i) =>
      rule.find.test(rule.operator ? outside : text) && !rule.skip?.test(text) ? [{ line: i + 1, code: lines[i].trim() }] : [],
    )
    if (!found.length) continue
    const key = found.map(({ line }) => line).join()
    const group = groups.get(key)
    if (group) group.rules.push(rule)
    else groups.set(key, { lines: found, rules: [rule] })
  }
  return [...groups.values()].sort((a, b) => a.lines[0].line - b.lines[0].line)
}

const SIGNS: [Language, RegExp][] = [
  ['php', /<\?php|\$\w+\s*=|\$this->/],
  ['csharp', /\busing System\b|\bnamespace \w|\bConsole\.|\bstring \w+ ?[(=,;)]|\.ToString\(|\bvar \w+ = new\b/],
  ['java', /\bpublic (?:static )?(?:final )?(?:class|void|String|int|record)\b|\bSystem\.out\.|\bprivate final\b|\bString \w+ [=(]/],
  ['go', /^\s*package \w+$|^\s*func [\w(]|:=/m],
  ['python', /^\s*(?:def|class|if|for|while|elif|else|try|with)\b[^\n]*:\s*$|^\s*(?:from \S+ )?import \w[\w., ]*$/m],
  ['ruby', /^\s*(?:end|require ['"].*|def \w[^:{\n]*)$|\bdo \|\w/m],
  ['js', /\b(?:const|let|function|=>|===|console\.log|require\(|export)\b|=>|===/],
]

export const guess = (code: string): Language | undefined => SIGNS.find(([, sign]) => sign.test(code))?.[0]

export const EXAMPLES: Record<Language, string> = {
  js: `function invoice(items, note) {
  const net = items.reduce((sum, item) => sum + Number(item.price), 0)
  const names = items.map((item) => item.name).sort()
  const label = note.trim().slice(0, 20)
  return JSON.stringify({ total: net.toFixed(2), names, label })
}`,
  python: `def invoice(prices, note, offset):
    total = round(sum(prices), 1)
    label = note[:20]
    page = offset // 10
    return json.dumps({"total": total, "label": label, "page": page})`,
  java: `static String invoice(List<Double> prices, String note) {
    double total = prices.stream().mapToDouble(p -> p).sum();
    String label = note.trim();
    if (label.length() > 20) label = label.substring(0, 20);
    return String.format("%s: %.2f", label, total);
}`,
  csharp: `static string Invoice(List<double> prices, List<string> names, string note)
{
    var total = Math.Round(prices.Sum(), 1);
    names.Sort();
    var label = note.Length > 20 ? note.Substring(0, 20) : note;
    return JsonSerializer.Serialize(new { total, names, label });
}`,
  go: `func invoice(total float64, note string) (string, error) {
	label := strings.ToUpper(note)
	out, err := json.Marshal(map[string]string{
		"label": label,
		"total": fmt.Sprint(total),
	})
	return string(out), err
}`,
  php: `function invoice(array $prices, string $note, string $page): string {
    $total = number_format(array_sum($prices), 2);
    $label = strtoupper(substr(trim($note), 0, 20));
    return json_encode(['total' => $total, 'label' => $label, 'page' => (int) $page]);
}`,
  ruby: `def invoice(total, note, offset)
  label = note.strip[0, 20]
  page = offset / 10
  "#{label}: #{total.to_s} (page #{page})"
end`,
}
