import assert from 'node:assert/strict'
import test from 'node:test'
import {
  isSupportedReleaseDownloadInventory,
  releaseDownloadBase,
  releaseDownloadInventory,
} from '../lib/releaseDownloads.ts'

test('accepts exactly the legacy or complete musl release inventory', () => {
  const legacy = releaseDownloadInventory('v1.2.3', false)
  const musl = releaseDownloadInventory('v1.2.3', true)

  assert.equal(isSupportedReleaseDownloadInventory(legacy), true)
  assert.equal(isSupportedReleaseDownloadInventory(musl), true)
  assert.equal(
    isSupportedReleaseDownloadInventory(musl.filter(url => !url.includes('aarch64-unknown-linux-musl'))),
    false,
  )
  assert.equal(
    isSupportedReleaseDownloadInventory([...legacy, `${releaseDownloadBase}v1.2.3/unexpected.tar.gz`]),
    false,
  )
})
