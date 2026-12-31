import { test } from 'node:test'
import assert from 'node:assert/strict'
import { isPostShape, isRulesRemote, reason, rulesCheckoutPresent, ruleGuard, stampAgent } from './logic.ts'

const home = '/Users/me'
const checkout = '/Users/me/Projects/agent-sync-data'
const REASON = reason(checkout)
const g = (tool: string, input: Record<string, unknown>, allowedCwd = false) => ruleGuard({ tool, input, home, allowedCwd, checkout })

test('remote check', () => {
  assert.equal(isRulesRemote('https://github.com/ann/claude-sync-data.git\n'), true)
  assert.equal(isRulesRemote('git@github.com:ann/claude-sync.git'), true)
  assert.equal(isRulesRemote('git@github.com:ann/agent-sync-data.git'), true)
  assert.equal(isRulesRemote('https://github.com/ann/other.git'), false)
})
test('refuses edits to global CLAUDE.md', () => {
  for (const t of ['Edit', 'Write', 'MultiEdit']) assert.equal(g(t, { file_path: '/Users/me/.claude/CLAUDE.md' }), REASON)
  assert.equal(g('NotebookEdit', { notebook_path: '/Users/me/.claude/CLAUDE.md' }), REASON)
  assert.equal(g('Edit', { file_path: '~/.claude/CLAUDE.md' }), REASON)
})
test('refuses the rule files and personal clones of both names (the old claude-sync ones too)', () => {
  assert.equal(g('Edit', { file_path: '/Users/me/.claude-sync/groups/x/CLAUDE.md' }), REASON)
  assert.equal(g('Edit', { file_path: '/Users/me/x/claude-sync-personal/p/rules.md' }), REASON)
  assert.equal(g('Bash', { command: 'cd ~/.claude-sync/claude-sync-personal && git push' }), REASON)
})

test('refuses agent-sync rule files and personal clones', () => {
  assert.equal(g('Edit', { file_path: '/Users/me/.agent-sync/groups/x/CLAUDE.md' }), REASON)
  assert.equal(g('Write', { file_path: '/Users/me/.agent-sync/personal/rules.md' }), REASON)
  assert.equal(g('Edit', { file_path: '/Users/me/.agent-sync/a/AGENTS.md' }), REASON)
  assert.equal(g('Edit', { file_path: '/Users/me/x/agent-sync-personal/p/rules.md' }), REASON)
})
test('refuses Bash writes to rule files', () => {
  for (const c of ['echo x >> ~/.claude/CLAUDE.md', 'sed -i "" s/a/b/ ~/.claude/CLAUDE.md', 'tee ~/.claude/CLAUDE.md', 'perl -pi -e 1 ~/.claude/CLAUDE.md',
    "python3 -c \"open('/Users/me/.claude/CLAUDE.md','w')\"", 'mv a ~/.claude/CLAUDE.md', 'cp a ~/.agent-sync/groups/g/CLAUDE.md', 'cd ~/.agent-sync/agent-sync-personal && git push'])
    assert.equal(g('Bash', { command: c }), REASON)
})
test('refuses Bash writes through a redirect, sed -i or cp onto a rule file', () => {
  for (const c of ['echo x > ~/.claude/CLAUDE.md', 'echo x >~/.claude/CLAUDE.md', 'cat a | tee -a ~/.claude/CLAUDE.md', 'sed -i.bak s/a/b/ ~/.claude/CLAUDE.md', 'cp -f a ~/.claude/CLAUDE.md'])
    assert.equal(g('Bash', { command: c }), REASON)
})
test('allows a heredoc script that only mentions a rule file', () => {
  const c = "cat > /tmp/s.mjs <<'EOF'\nconst f = () => 1 // reads ~/.claude/CLAUDE.md\nEOF\nnode /tmp/s.mjs"
  assert.equal(g('Bash', { command: c }), undefined)
  assert.equal(g('Bash', { command: 'grep foo ~/.claude/CLAUDE.md > /tmp/out.txt' }), undefined)
  assert.equal(g('Bash', { command: 'echo "see ~/.claude/CLAUDE.md => x" > notes.txt' }), undefined)
  assert.equal(g('Bash', { command: 'git push origin f' }), undefined)
})
test('refuses rule skills', () => {
  for (const s of ['group-memory', 'personal-rule', 'personal-rules:personal-rule']) assert.equal(g('Skill', { skill: s }), REASON)
})
test('allows inside the rules checkouts', () => {
  assert.equal(g('Edit', { file_path: '/Users/me/.claude/CLAUDE.md' }, true), undefined)
  assert.equal(g('Skill', { skill: 'group-memory' }, true), undefined)
  assert.equal(g('Bash', { command: 'echo x >> ~/.claude/CLAUDE.md' }, true), undefined)
})
test('never refuses reads', () => {
  assert.equal(g('Read', { file_path: '/Users/me/.claude/CLAUDE.md' }), undefined)
  assert.equal(g('Bash', { command: 'cat ~/.claude/CLAUDE.md' }), undefined)
  assert.equal(g('Bash', { command: 'grep foo ~/.claude/CLAUDE.md' }), undefined)
})
test('project CLAUDE.md, AGENTS.md, memory and other skills stay editable', () => {
  assert.equal(g('Edit', { file_path: '/Users/me/Projects/app/CLAUDE.md' }), undefined)
  assert.equal(g('Edit', { file_path: '/Users/me/Projects/app/AGENTS.md' }), undefined)
  assert.equal(g('Write', { file_path: '/Users/me/.claude/projects/-x/memory/MEMORY.md' }), undefined)
  assert.equal(g('Edit', { file_path: '/Users/me/.agent-sync/groups/x/settings.json' }), undefined)
  assert.equal(g('Skill', { skill: 'init' }), undefined)
  assert.equal(g('Bash', { command: 'echo x > notes.txt' }), undefined)
})

test('post shapes for the compliance gate', () => {
  for (const c of ['gh pr create --title x', 'gh pr comment 3 -b x', 'gh pr edit 3', 'gh pr review 3', 'gh issue comment 4 -b x', 'gh api repos/o/r/issues/1/comments -f body=x', 'git push origin f']) assert.equal(isPostShape(c), true)
  for (const c of ['ls', 'gh pr view 3', 'gh api repos/o/r/issues/1/comments', 'git status']) assert.equal(isPostShape(c), false)
})
test('stampAgent stamps the reviewer and refuses the author session', () => {
  assert.equal(stampAgent('ls', 'a'), null)
  const denied = stampAgent('node r/rule.mjs check --record f.json', undefined)
  assert.ok(denied && 'deny' in denied)
  assert.deepEqual(stampAgent('node r/rule.mjs check --record f.json --agent evil', 'a1'), { command: 'node r/rule.mjs check --record f.json --agent a1' })
})
test('reason names the found path', () => {
  const message = reason('/x/rules')
  assert.ok(message.includes('group repo (/x/rules)'))
  assert.ok(!message.includes('~/Projects'))
})
test('rulesCheckoutPresent', async () => {
  const dir = '/Users/me/Projects/claude-sync-data'
  assert.equal(await rulesCheckoutPresent(home, () => false, () => 'https://github.com/ann/claude-sync-data.git'), undefined)
  assert.equal(await rulesCheckoutPresent(home, (p) => p === dir, () => 'https://github.com/ann/claude-sync-data.git'), dir)
  assert.equal(await rulesCheckoutPresent(home, () => true, () => 'https://github.com/ann/other.git'), undefined)
  assert.equal(await rulesCheckoutPresent(home, () => true, () => undefined), undefined)
})
