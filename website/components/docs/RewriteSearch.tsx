import { useEffect, useState } from 'react'

function filterRows(text: string) {
  const words = text.toLowerCase().split(/[\s,]+/).filter(Boolean)
  let all = 0
  let found = 0
  document.querySelectorAll<HTMLElement>('#main-content table').forEach((table) => {
    let here = 0
    table.querySelectorAll<HTMLElement>('tbody tr').forEach((row) => {
      const line = (row.textContent ?? '').toLowerCase()
      row.hidden = !words.every((word) => line.includes(word))
      all++
      if (!row.hidden) here++
    })
    found += here
    table.hidden = !here
    let heading = table.previousElementSibling as HTMLElement | null
    while (heading && heading.tagName !== 'H2') heading = heading.previousElementSibling as HTMLElement | null
    if (heading) heading.hidden = !here
  })
  return found === all ? `${all} programs` : `${found} of ${all} programs`
}

export default function RewriteSearch() {
  const [ready, setReady] = useState(false)
  const [text, setText] = useState('')
  const [count, setCount] = useState('')
  useEffect(() => {
    const given = new URLSearchParams(location.search).get('q') ?? ''
    setText(given)
    setCount(filterRows(given))
    setReady(true)
  }, [])

  const search = (next: string) => {
    setText(next)
    setCount(filterRows(next))
    history.replaceState(history.state, '', `${location.pathname}${next.trim() ? `?q=${encodeURIComponent(next.trim())}` : ''}${location.hash}`)
  }

  return (
    <section id="rewrite-search" aria-label="Search the list" className="my-7 rounded-xl border border-line bg-card p-5 sm:p-7">
      <div className="flex flex-wrap justify-between gap-x-3 font-medium">
        <label htmlFor="rewrite-query">Search the list</label>
        <span role="status" className="text-rust">{count}</span>
      </div>
      <input
        disabled={!ready}
        type="search"
        id="rewrite-query"
        value={text}
        placeholder="Django, for example"
        autoComplete="off"
        spellCheck={false}
        onChange={(e) => search(e.target.value)}
        className="mt-3 block w-full rounded-lg border border-line bg-bg px-3.5 py-2.5"
      />
    </section>
  )
}
