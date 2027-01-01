import Navbar from '../../components/site/Navbar' with { island: 'load' }
import LegalPage from '../../components/site/LegalPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

export default function CompanyLicense() {
  return (
    <LegalPage
      navbar={<Navbar currentPath="/companies/license" locale="en" ui={messages('en').ui} nav={localizedNav('en')} />}
    >
      <h1>License for the Rust Anything company pack</h1>
      <p>This is an agreement between the company named on the invoice ("you") and Erkam Yaman in Istanbul, Türkiye, who makes Rust Anything ("I"). It starts when you buy the pack.</p>
      <h2>What you get</h2>
      <ul>
        <li>The files in this folder.</li>
        <li>For 12 months after the purchase: new versions of these files, and the online service at mcp.rustanything.ai with one key.</li>
      </ul>
      <p>Nothing renews and nothing more is charged. After the 12 months the key stops working. The files stay yours to use.</p>
      <h2>Who may use it</h2>
      <p>One company, and everybody who works on its two ports: employees, freelancers and contractors. I do not count seats. People from outside your company may use the files and the key only for these two ports. When their work is done, they delete their copies.</p>
      <p>The key belongs to the whole team. The rule on the website that a license is for one developer is about the Pro plans, not about this pack. Keep the key inside the team. I may stop a key that is passed on to others, resold or used to attack the service.</p>
      <h2>What a port is</h2>
      <p>A port is one codebase that moves to Rust, all of it or a part. A codebase is one repository, or one folder of a larger repository, that is built and released as one program or library.</p>
      <ul>
        <li>You may use the pack on the same port as often as you like, for as long as you like.</li>
        <li>Measuring a program to find out whether a port is worth it does not count as a port.</li>
        <li>There is no date by which the second port has to start.</li>
      </ul>
      <p>Example: a web shop and its invoice program are released separately. They are two ports. Ten functions of the web shop, moved one after the other, are one port.</p>
      <p>For a third port you need another pack.</p>
      <h2>What you may do</h2>
      <p>For your two ports you may use, copy and change all files for ever, and keep them in your company's private repositories.</p>
      <p>Everything that is made with the pack in your project belongs to you: the Rust code, the recordings, the handover pages and the skill for your project, also where they contain sentences from my templates.</p>
      <h2>What you may not do</h2>
      <p>You may not sell, rent out, publish or give away the files of this pack, changed or unchanged. Do not put them into a public repository.</p>
      <h2>Other licenses</h2>
      <ul>
        <li>The Rust Anything command line tool is not part of this license. It is open source under the <a href="https://github.com/erkamyaman/rust-anything#license">MIT license</a>.</li>
        <li>The folder <code>sample/fuse-rs</code> is under the Apache License 2.0, see the <code>LICENSE</code> and <code>NOTICE</code> files there.</li>
      </ul>
      <h2>If your company is sold</h2>
      <p>If somebody buys your company, or the part of it that owns a port, this license goes along with it. Write to me with the new company's name. It stays one license for the same two ports. It cannot be split, and it does not cover other programs of the new owner.</p>
      <h2>No warranty</h2>
      <p>You get the files and the online service as they are. I cannot promise that they are free of errors or that the service is always available.</p>
      <p>A passing check means that the Rust code gave the same answers in the cases you recorded. It does not prove that the code is correct or secure. Review and test a port before you rely on it.</p>
      <h2>Liability</h2>
      <p>As far as the law allows, I am not liable for indirect losses such as lost profit or lost data, and everything I may owe you because of this pack is together at most the price you paid for it. Nothing here limits liability that the law does not let me limit.</p>
      <h2>If somebody breaks these rules</h2>
      <p>I write to you first. If it is not put right within 30 days, this license ends and you delete the files. What you made with them stays yours.</p>
      <h2>Payment, tax and refunds</h2>
      <p><a href="https://polar.sh/legal/terms">Polar</a> is the seller. It takes the payment and handles tax and the invoice. Questions about an order go to <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a>, with the order number. These rules do not take away any right to a refund that the law gives you.</p>
      <p>The <a href="/terms">terms</a> and the <a href="/privacy">privacy page</a> of the website also count. Where they say something else about this pack, this license counts. It also stands at <a href="/companies/license">rustanything.ai/companies/license</a>.</p>
    </LegalPage>
  )
}
