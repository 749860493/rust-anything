export const releaseDownloadBase = 'https://github.com/erkamyaman/rust-anything/releases/download/'

export function releaseDownloadInventory(tag: string, includeMusl: boolean) {
  const targets = [
    'aarch64-apple-darwin.tar.gz',
    'x86_64-apple-darwin.tar.gz',
    'aarch64-unknown-linux-gnu.tar.gz',
    'x86_64-unknown-linux-gnu.tar.gz',
    ...(includeMusl ? ['aarch64-unknown-linux-musl.tar.gz', 'x86_64-unknown-linux-musl.tar.gz'] : []),
    'x86_64-pc-windows-msvc.zip',
  ]
  const files = targets.map(target => `rust-anything-${tag}-${target}`)
  files.push(`rust-anything_${tag.slice(1)}-1_amd64.deb`, `rust-anything_${tag.slice(1)}-1_arm64.deb`, 'SHA256SUMS')
  return files.map(file => `${releaseDownloadBase}${tag}/${file}`)
}

export function isSupportedReleaseDownloadInventory(files: string[]) {
  if (new Set(files).size !== files.length) return false
  const tag = files[0]?.slice(releaseDownloadBase.length).split('/')[0]
  if (!tag || !/^v\d+\.\d+\.\d+$/.test(tag)) return false
  const actual = [...files].sort()
  return [false, true].some(includeMusl => {
    const expected = releaseDownloadInventory(tag, includeMusl).sort()
    return actual.length === expected.length && actual.every((file, index) => file === expected[index])
  })
}
