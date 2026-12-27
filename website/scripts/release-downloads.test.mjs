import assert from 'node:assert/strict'
import test from 'node:test'
import {
  isSupportedReleaseDownloadInventory,
  releaseDownloadBase,
  releaseDownloadInventory,
} from '../lib/releaseDownloads.ts'

test('accepts exactly the legacy or complete musl release inventory', () => {
  const legacy = [
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-aarch64-apple-darwin.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-apple-darwin.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-aarch64-unknown-linux-gnu.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-unknown-linux-gnu.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-pc-windows-msvc.zip',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything_1.2.3-1_amd64.deb',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything_1.2.3-1_arm64.deb',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/SHA256SUMS',
  ]
  const musl = [
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-aarch64-apple-darwin.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-apple-darwin.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-aarch64-unknown-linux-gnu.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-unknown-linux-gnu.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-aarch64-unknown-linux-musl.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-unknown-linux-musl.tar.gz',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything-v1.2.3-x86_64-pc-windows-msvc.zip',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything_1.2.3-1_amd64.deb',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/rust-anything_1.2.3-1_arm64.deb',
    'https://github.com/erkamyaman/rust-anything/releases/download/v1.2.3/SHA256SUMS',
  ]

  assert.equal(isSupportedReleaseDownloadInventory(legacy), true)
  assert.equal(isSupportedReleaseDownloadInventory(musl), true)
  assert.deepEqual(releaseDownloadInventory('v1.2.3', false).sort(), [...legacy].sort())
  assert.deepEqual(releaseDownloadInventory('v1.2.3', true).sort(), [...musl].sort())
  assert.equal(
    isSupportedReleaseDownloadInventory(musl.filter(url => !url.includes('aarch64-unknown-linux-musl'))),
    false,
  )
  assert.equal(
    isSupportedReleaseDownloadInventory([...legacy, `${releaseDownloadBase}v1.2.3/unexpected.tar.gz`]),
    false,
  )
})
