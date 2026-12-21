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
        className="inline-flex items-center justify-center gap-2 w-full mb-1 sm:mb-0 sm:w-auto sm:float-end sm:ms-2 cursor-pointer disabled:cursor-wait disabled:opacity-60 rounded-md bg-rust px-3 py-2 font-semibold text-white dark:text-black hover:underline"
        disabled={!ready}
        onClick={copy}
        aria-live="polite"
      >
        <svg
          aria-hidden="true"
          className="shrink-0"
          width="18"
          height="18"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          {copied ? (
            <path d="m4 12 5 5L20 6" />
          ) : (
            <>
              <path d="M12 7V3H9M2 12v3m20-3v3" />
              <rect x="4" y="7" width="16" height="13" rx="4" />
              <path d="M9 12v3m6-3v3" />
            </>
          )}
        </svg>
        {copied ? copiedLabel : label}
      </button>
      <details open={failed || undefined}>
        <summary className="flex w-fit cursor-pointer items-center gap-2 py-1 font-medium text-muted hover:text-fg">
          <img src="/logo-mark-96.webp" alt="" width={28} height={28} className="shrink-0" />
          {preview}
        </summary>
        <p className="clear-both mt-2 select-all border-t border-line pt-3 pb-2 leading-relaxed whitespace-pre-line [overflow-wrap:anywhere]">{prompt}</p>
      </details>
    </div>
  )
}
