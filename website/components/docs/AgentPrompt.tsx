import { useEffect, useState } from 'react'
import useCopy from '../useCopy'

interface Props {
  prompt: string
  label: string
  copiedLabel: string
  preview: string
}

export default function AgentPrompt({ prompt, label, copiedLabel, preview }: Props) {
  const [ready, setReady] = useState(false)
  useEffect(() => setReady(true), [])
  const { copy, copied, failed } = useCopy(prompt)
  return (
    <div className="mb-5 flow-root rounded-lg border border-line bg-card px-3 py-2 text-sm" data-nosnippet="" data-agent-prompt="">
      <button
        type="button"
        className="float-end ms-2 cursor-pointer disabled:cursor-wait disabled:opacity-60 rounded-md bg-rust px-3 py-2 font-semibold text-white dark:text-black hover:underline"
        disabled={!ready}
        onClick={copy}
        aria-live="polite"
      >
        {copied ? copiedLabel : label}
      </button>
      <details open={failed || undefined}>
        <summary className="w-fit cursor-pointer py-2 font-medium text-muted hover:text-fg">{preview}</summary>
        <p className="clear-both mt-2 select-all border-t border-line pt-3 pb-2 leading-relaxed whitespace-pre-line [overflow-wrap:anywhere]">{prompt}</p>
      </details>
    </div>
  )
}
