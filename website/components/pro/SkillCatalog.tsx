import { proSkills } from '../../lib/proSkills'

export default function SkillCatalog() {
  return (
    <section id="skills" aria-labelledby="skills-title" className="mt-14 scroll-mt-24 border-t border-line pt-10">
      <div className="grid gap-x-14 gap-y-6 lg:grid-cols-[1fr_2fr]">
        <div>
          <h2 id="skills-title" className="font-display text-3xl font-semibold tracking-tight text-balance">
            Seven migration skills
          </h2>
          <p className="mt-3 max-w-lg leading-relaxed text-muted">
            Each skill gives your coding agent a workflow for a specific task. Use the skill name to request it from the
            Pro MCP server.
          </p>
          <a href="/pro/setup#install-skills" className="mt-5 inline-block font-medium underline underline-offset-4 hover:text-rust">
            How to install a skill
          </a>
        </div>
        <dl className="divide-y divide-line">
          {proSkills.map((skill) => (
            <div key={skill.id} className="py-5 first:pt-0 last:pb-0">
              <dt className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <span className="text-[17px] font-semibold">{skill.title}</span>
                <code className="font-mono text-[13px] text-rust">{skill.id}</code>
              </dt>
              <dd className="mt-1.5 max-w-2xl text-[15px] leading-relaxed text-muted">{skill.description}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  )
}
