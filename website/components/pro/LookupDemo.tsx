export default function LookupDemo() {
  return (
    <figure className="min-w-0 overflow-hidden rounded-xl border border-line bg-screen text-screen-fg">
      <figcaption className="flex flex-wrap justify-between gap-2 border-b border-white/15 px-5 py-4 font-mono text-xs text-[#bcbdbd]">
        <span>crate_lookup</span>
        <span>Illustrative example</span>
      </figcaption>
      <div className="space-y-5 p-5 sm:p-6">
        <p className="flex flex-wrap items-baseline gap-3 font-mono text-xl font-medium sm:text-2xl">
          <span>axios</span>
          <span className="text-[#e0763f]">→</span>
          <span>reqwest</span>
        </p>
        <h2 className="text-lg font-semibold">What happens on HTTP 404?</h2>
        <dl className="space-y-4 text-sm leading-relaxed">
          <div className="border-s-2 border-white/30 ps-4">
            <dt className="font-mono text-[#ffc09f]">Node.js</dt>
            <dd>Axios rejects the request by default. The caller enters its error handler.</dd>
          </div>
          <div className="border-s-2 border-[#e0763f] ps-4">
            <dt className="font-mono text-[#ffc09f]">Rust</dt>
            <dd>
              Reqwest can return <code>Ok(response)</code> for a 404. Call <code>error_for_status()</code> to turn 4xx
              and 5xx responses into errors.
            </dd>
          </div>
        </dl>
        <details className="group border-t border-white/15 pt-2 text-sm">
          <summary className="flex cursor-pointer items-center justify-between py-2 font-medium text-[#ffc09f]">
            How to verify the change{' '}
            <span aria-hidden="true" className="group-open:rotate-45">
              +
            </span>
          </summary>
          <p className="mt-2 leading-relaxed">
            Record a missing resource and a successful request. Replay both and compare the caller’s return value or
            error. Check redirects separately.
          </p>
          <p className="mt-3">
            <a className="underline underline-offset-4" href="/verify#replay">
              See the free verifier catch a changed response in json-server
            </a>
          </p>
          <p className="mt-3 flex flex-wrap gap-4 underline-offset-4">
            <a className="underline" href="https://axios-http.com/docs/handling_errors">
              Axios errors
            </a>
            <a
              className="underline"
              href="https://docs.rs/reqwest/latest/reqwest/struct.Response.html#method.error_for_status"
            >
              Reqwest reference
            </a>
          </p>
        </details>
      </div>
    </figure>
  )
}
