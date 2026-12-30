---
title: "Email validation: ten checks agree on 15 of 50 addresses"
description: "Zod, Valibot, Angular, PHP, Ruby, Go, .NET and Chrome on the same 50 email addresses: who refuses real ones, who lets typos through, and what to do."
date: "2026-12-30"
image: /posts/email-validation-form-and-server.png
---

# Email validation: ten checks agree on 15 of 50 addresses

Sometimes a form says your email is fine, and then the server says it isn't. I wanted to know how easily that happens. So I gave ten email checks the same 50 addresses: the email field in Chrome, Angular, Zod, Valibot, validator.js, Ajv, PHP, Ruby, Go and .NET. All of them with their default settings.

They agree on 15. For the other 35, the answer depends on the tool you picked.

![Ten email checks and 50 addresses, a white square for accepted and a grey one for refused. .NET accepts 46, Go 38, Chrome 31, Ruby 28, Angular and Ajv 24, validator.js 23, PHP 22, Zod 16 and Valibot 13. All ten give the same answer for 15 addresses.](/posts/email-validation-form-and-server.png)

## Good addresses they refuse

| Address | Refused by |
| --- | --- |
| `o'brien@example.com` | Valibot |
| `ada&bob@example.com` | Valibot, Zod |
| `ada/work@example.com` | Valibot, Zod |
| `ada@münchen.de` | Valibot, Zod, Angular, Ajv, PHP, Ruby |
| `jörg@example.com` | Valibot, Zod, Angular, Ajv, PHP, Ruby, Chrome |

I'd worry about the first one. Gmail doesn't allow an apostrophe, but [Google Workspace does](https://support.google.com/a/answer/9193374), so O'Brien can have one at work. The [mail standard](https://www.rfc-editor.org/rfc/rfc5322#section-3.2.3) allows `&` and `/` too.

The umlaut is easy to miss. If you type `ada@münchen.de` into Chrome's email field, Chrome says it's fine and sends `ada@xn--mnchen-3ya.de`. That's the same domain in plain letters. Nine of the ten accept it. Valibot doesn't, because of the two hyphens in a row.

## Wrong ones they let through

| Address | Accepted by |
| --- | --- |
| `ada lovelace@example.com` | .NET |
| `Ada <ada@example.com>` | .NET, Go |
| `ada@-example.com` | .NET, Go |
| `ada..lovelace@example.com` | .NET, Ruby, Chrome |
| `ada@example` | .NET, Go, Ruby, Chrome, Angular |

.NET's `[EmailAddress]` only looks for one @ with something on both sides. Go's `mail.ParseAddress` reads addresses from a mail header, so a name in front is fine for it. And `ada@example` can be a real address inside a company network. In a sign-up form it's probably a typo.

## Why they differ

Most of this is on purpose. [Valibot](https://valibot.dev/api/email/) and [Zod](https://zod.dev/api#emails) say in their docs that they only want common addresses. The [HTML standard](https://html.spec.whatwg.org/multipage/input.html#valid-e-mail-address) has its own rule for email fields and calls it a "willful violation" of the mail standard, because the real rule isn't practical.

So each tool drew the line somewhere else. That's fine until your form uses one of them and your server another.

## What I'd do

**Use one rule on both sides.** I'd take the browser's, because your visitors meet it first anyway. This is it:

```js
/^[a-zA-Z0-9.!#$%&'*+\/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$/
```

You probably don't have to copy it. Ruby has it as `URI::MailTo::EMAIL_REGEXP`. Zod and Valibot have it too, it's just not their default:

```ts
z.email({ pattern: z.regexes.html5Email })

v.pipe(v.string(), v.rfcEmail())
```

These three gave the same answer on all 50 addresses.

**Cut the spaces on the server too.** Chrome removes a space before or after the address. Someone who calls your API directly doesn't get that.

**Then send a mail.** The browser's rule still lets `ada@example` and two dots in a row through, and no rule knows if an address exists. A link in a mail finds out. So use the check for typos, and don't turn O'Brien away.

## If your server is in Rust

I wanted the exact rules of validator.js in Rust, so I ported it with Claude Code. [validatorjs-rs](https://github.com/erkamyaman/validatorjs-rs) gives the same answer as the original on all 50 addresses. It's faster too: `is_email` takes 156 ns, `isEmail` in JavaScript 851 ns.

It has about 100 checks, not only the one for emails. To test them all, I saved what the original answers to 128,200 calls and asked Rust the same with [Rust Anything](/docs/introduction/quick-start), my open source tool. 128,175 answers are equal. The other 25 calls have half an emoji in them, and a Rust string can't hold that. [Here's how that went](/docs/real-world/validator-js).

## All 50 addresses

| Address | Accepted by |
| --- | --- |
| `ada@example.com` | all ten |
| `ada+news@example.com` | all ten |
| <code>ada.lovelace<wbr>@example.co.uk</code> | all ten |
| `ADA@EXAMPLE.COM` | all ten |
| `1234567890@example.com` | all ten |
| `ada_lovelace@example.com` | all ten |
| `ada-@example.com` | all ten |
| `ada@example.photography` | all ten |
| `ada@a.b.c.d.example.com` | all ten |
| 64 letters, then `@example.com` | all ten |
| `ada@`, then 243 letters and dots and `.com` | all ten |
| `o'brien@example.com` | all but Valibot |
| `ada@xn--mnchen-3ya.de` | all but Valibot |
| `ada&bob@example.com` | all but Zod, Valibot |
| `ada/work@example.com` | all but Zod, Valibot |
| <code>ada%example.org<wbr>@example.com</code> | all but Zod, Valibot |
| `ada!news@example.com` | all but Zod, Valibot |
| <code>bounce-1=ada=example.org<wbr>@example.com</code> | all but Zod, Valibot |
| `ada#1@example.com` | all but Zod, Valibot |
| `ada@example.c` | all but validator.js, Zod, Valibot |
| 65 letters, then `@example.com` | all but Angular, validator.js, PHP |
| `ada@example.123` | all but validator.js, PHP, Zod, Valibot |
| `ada@192.0.2.1` | all but validator.js, PHP, Zod, Valibot |
| `ada@example` | all but Ajv, validator.js, PHP, Zod, Valibot |
| `root@localhost` | all but Ajv, validator.js, PHP, Zod, Valibot |
| `ada@`, then 64 letters and `.com` | all but Chrome, Ruby, Angular, validator.js, PHP |
| `ada@münchen.de` | .NET, Go, Chrome, validator.js |
| <code>ada..lovelace<wbr>@example.com</code> | .NET, Chrome, Ruby |
| `.ada@example.com` | .NET, Chrome, Ruby |
| `ada.@example.com` | .NET, Chrome, Ruby |
| `ada@example-.com` | .NET, Go, Zod |
| `jörg@example.com` | .NET, Go, validator.js |
| `用户@例子.中国` | .NET, Go, validator.js |
| `ada@[192.0.2.1]` | .NET, Go, PHP |
| `"ada lovelace"@example.com` | .NET, Go, validator.js |
| `ada@example.com` with a space before it | .NET, Go, Chrome |
| `ada@example.com` with a space after it | .NET, Go, Chrome |
| `ada@exa_mple.com` | .NET, Go |
| `ada@-example.com` | .NET, Go |
| `😀@example.com` | .NET, Go |
| `ada@[IPv6:2001:db8::1]` | .NET, PHP |
| `Ada <ada@example.com>` | .NET, Go |
| `ada@example..com` | .NET |
| `ada@example.com.` | .NET |
| `ada(work)@example.com` | .NET |
| `ada lovelace@example.com` | .NET |
| two addresses with a comma between them | none |
| `ada@bob@example.com` | none |
| `ada.example.com` | none |
| `@example.com` | none |

Chrome 159, Angular 22.3, Zod 4.6.7, Valibot 1.6.0, validator.js 13.15, Ajv with ajv-formats 3.0.1, PHP 8.5 (`filter_var`), Ruby 4.0, Go 1.24 (`mail.ParseAddress`) and .NET 11 (`[EmailAddress]`). For Chrome I typed each address into the field. I haven't tested Safari, Firefox, Python or Java.
