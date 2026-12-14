#!/usr/bin/env ruby

require 'fileutils'
require 'open3'
require 'tmpdir'
require 'yaml'

workflow = YAML.load_file(ARGV.fetch(0, File.expand_path('../.github/workflows/release.yml', __dir__)))
verify = workflow.fetch('jobs').fetch('verify').fetch('steps')
publish = workflow.fetch('jobs').fetch('publish').fetch('steps')
crates = workflow.fetch('jobs').fetch('crates-io').fetch('steps')

def step(steps, name)
  steps.find { |entry| entry['name'] == name }.fetch('run')
end

def check(condition, message)
  abort message unless condition
end

def git(dir, *args)
  stdout, stderr, status = Open3.capture3('git', '-C', dir, *args)
  check(status.success?, "fixture git failed: #{stderr}")
  stdout.strip
end

def run_step(script, dir, env, expected, output = {})
  path = File.join(dir, 'step-output')
  File.write(path, '')
  stdout, stderr, status = Open3.capture3(env.merge('GITHUB_OUTPUT' => path), 'bash', '-c', script, chdir: dir)
  check(status.success? == expected, "unexpected step result: #{stdout}#{stderr}")
  check(File.read(path).lines.map(&:strip).sort == output.map { |key, value| "#{key}=#{value}" }.sort,
        'unexpected workflow outputs')
end

Dir.mktmpdir('release-workflow-selftest-') do |dir|
  git(dir, 'init', '-q')
  git(dir, 'config', 'user.name', 'release-fixture')
  git(dir, 'config', 'user.email', '322824348+mb2090@users.noreply.github.com')
  git(dir, 'config', 'commit.gpgsign', 'false')
  git(dir, 'config', 'tag.gpgsign', 'false')
  keygen = lambda do |name|
    path = File.join(dir, name)
    stdout, stderr, status = Open3.capture3('ssh-keygen', '-q', '-t', 'ed25519', '-N', '', '-C', name, '-f', path)
    check(status.success?, "fixture SSH key generation failed: #{stdout}#{stderr}")
    path
  end
  trusted_key = keygen.call('trusted-key')
  untrusted_key = keygen.call('untrusted-key')
  git(dir, 'config', 'gpg.format', 'ssh')
  git(dir, 'config', 'user.signingkey', trusted_key)
  FileUtils.mkdir_p(File.join(dir, '.github'))
  signers_path = File.join(dir, '.github', 'release-signers')
  File.write(signers_path, "# Trusted signers\nrelease-signer namespaces=\"git\" #{File.read(trusted_key + '.pub')}")
  File.write(File.join(dir, 'Cargo.toml'), "[workspace.package]\nversion = \"0.1.3\"\n")
  git(dir, 'add', 'Cargo.toml', '.github/release-signers')
  git(dir, 'commit', '-qm', 'Release fixture')
  commit = git(dir, 'rev-parse', 'HEAD')
  git(dir, 'update-ref', 'refs/remotes/origin/main', commit)
  git(dir, 'tag', '-s', 'v0.1.3', '-m', 'Fixture')
  object = git(dir, 'rev-parse', 'refs/tags/v0.1.3')
  env = { 'TAG' => 'v0.1.3', 'GITHUB_EVENT_NAME' => 'workflow_dispatch', 'GITHUB_REF' => 'refs/heads/main',
          'EXPECTED_COMMIT' => '' }

  select = step(verify, 'Select release tag')
  run_step(select, dir, env, true, 'tag' => 'v0.1.3')
  ['', 'main', 'v01.1.3', 'v0.1.3/other', 'v0.1.3;touch injected'].each do |invalid|
    run_step(select, dir, env.merge('TAG' => invalid), false)
  end
  check(!File.exist?(File.join(dir, 'injected')), 'tag input executed a shell command')
  run_step(select, dir, env.merge('GITHUB_REF' => 'refs/heads/other'), false)
  run_step(select, dir, env.merge('GITHUB_EVENT_NAME' => 'push', 'GITHUB_REF' => 'refs/tags/v0.1.3'), true,
           'tag' => 'v0.1.3')

  tag_check = step(verify, 'Check the tag')
  expected = { 'commit' => commit, 'tag_object' => object }
  run_step(tag_check, dir, env, true, expected)
  run_step(tag_check, dir, env.merge('EXPECTED_COMMIT' => commit), true, expected)
  run_step(tag_check, dir, env.merge('EXPECTED_COMMIT' => '0' * 40), false)
  run_step(tag_check, dir, env.merge('TAG' => 'v0.1.4'), false)
  git(dir, 'tag', 'v0.1.4')
  run_step(tag_check, dir, env.merge('TAG' => 'v0.1.4'), false)
  git(dir, 'tag', '-a', '-f', 'v0.1.3', '-m', 'Unsigned fixture')
  run_step(tag_check, dir, env, false)
  git(dir, 'update-ref', 'refs/tags/v0.1.3', object)

  # The signature is checked against the committed trusted signers, not just
  # looked for. Each tag below has its own matching version so only the
  # signature can make the step fail.
  signed_tag = lambda do |version, key, message = 'Fixture'|
    git(dir, 'config', 'user.signingkey', key)
    git(dir, 'tag', '-s', "v#{version}", '-m', message)
    git(dir, 'config', 'user.signingkey', trusted_key)
  end
  at_version = lambda do |version, &block|
    File.write(File.join(dir, 'Cargo.toml'), "[workspace.package]\nversion = \"#{version}\"\n")
    block.call
    git(dir, 'checkout', '--', 'Cargo.toml')
  end
  signed_tag.call('0.2.0', trusted_key)
  at_version.call('0.2.0') do
    run_step(tag_check, dir, env.merge('TAG' => 'v0.2.0'), true,
             'commit' => commit, 'tag_object' => git(dir, 'rev-parse', 'refs/tags/v0.2.0'))
  end
  git(dir, 'tag', '-a', 'v0.2.1', '-m', "Marker only\n\n-----BEGIN SSH SIGNATURE-----\nfixture\n-----END SSH SIGNATURE-----")
  git(dir, 'tag', '-a', 'v0.2.2', '-m', "Marker only\n\n-----BEGIN PGP SIGNATURE-----\nfixture\n-----END PGP SIGNATURE-----")
  signed_tag.call('0.2.3', untrusted_key)
  signed_tag.call('0.2.4', trusted_key)
  signed_tag.call('0.2.5', trusted_key)
  raw = git(dir, 'cat-file', 'tag', 'refs/tags/v0.2.4')
  tampered = raw.sub('tag v0.2.4', 'tag v0.2.4').sub("\nFixture\n", "\nTampered\n")
  check(tampered != raw, 'fixture did not change the signed message')
  malformed = raw.sub(/(-----BEGIN SSH SIGNATURE-----\n.)./m) { "#{$1}A" }
  check(malformed != raw, 'fixture did not change the signature block')
  write_tag = lambda do |name, body|
    stdout, stderr, status = Open3.capture3('git', '-C', dir, 'hash-object', '-t', 'tag', '-w', '--stdin', stdin_data: body + "\n")
    check(status.success?, "fixture tag write failed: #{stderr}")
    git(dir, 'update-ref', "refs/tags/#{name}", stdout.strip)
  end
  write_tag.call('v0.2.4', tampered)
  write_tag.call('v0.2.5', malformed)
  %w[0.2.1 0.2.2 0.2.3 0.2.4 0.2.5].each do |version|
    at_version.call(version) { run_step(tag_check, dir, env.merge('TAG' => "v#{version}"), false) }
  end
  # Without a trusted signer set nothing verifies, even a tag the key signed.
  at_version.call('0.2.0') do
    File.write(signers_path, "# Nobody is trusted yet\n")
    run_step(tag_check, dir, env.merge('TAG' => 'v0.2.0'), false)
    File.delete(signers_path)
    run_step(tag_check, dir, env.merge('TAG' => 'v0.2.0'), false)
    git(dir, 'checkout', '--', '.github/release-signers')
  end

  # The job that holds the registry token repeats the check on its own checkout.
  token_gate = step(crates, 'Verify the tag signature before any credential is used')
  gate_env = { 'TAG' => 'v0.1.3', 'RELEASE_COMMIT' => commit }
  run_step(token_gate, dir, gate_env, true)
  run_step(token_gate, dir, gate_env.merge('RELEASE_COMMIT' => '0' * 40), false)
  %w[0.2.1 0.2.2 0.2.3 0.2.4 0.2.5].each do |version|
    run_step(token_gate, dir, gate_env.merge('TAG' => "v#{version}"), false)
  end
  File.write(signers_path, "# Nobody is trusted yet\n")
  run_step(token_gate, dir, gate_env, false)
  git(dir, 'checkout', '--', '.github/release-signers')

  File.write(File.join(dir, 'Cargo.toml'), "[workspace.package]\nversion = \"0.1.4\"\n")
  run_step(tag_check, dir, env, false)
  File.write(File.join(dir, 'Cargo.toml'), "[workspace.package]\nversion = \"0x1x3\"\n")
  run_step(tag_check, dir, env, false)
  git(dir, 'checkout', '--', 'Cargo.toml')
  git(dir, 'commit', '--allow-empty', '-qm', 'Not released')
  newer = git(dir, 'rev-parse', 'HEAD')
  run_step(tag_check, dir, env, false)
  git(dir, 'update-ref', 'refs/remotes/origin/main', newer)
  git(dir, 'checkout', '-q', '--detach', commit)
  run_step(tag_check, dir, env, true, expected)
  git(dir, 'update-ref', 'refs/remotes/origin/main', newer)
  git(dir, 'checkout', '-q', '--orphan', 'unrelated')
  git(dir, 'commit', '--allow-empty', '-qm', 'Unrelated main')
  git(dir, 'update-ref', 'refs/remotes/origin/main', 'HEAD')
  git(dir, 'checkout', '-q', '--detach', commit)
  run_step(tag_check, dir, env, false)

  checkout = step(publish, 'Check publication checkout')
  publication_env = env.merge('RELEASE_COMMIT' => commit, 'TAG_OBJECT' => object)
  run_step(checkout, dir, publication_env, true)
  run_step(checkout, dir, publication_env.merge('RELEASE_COMMIT' => newer), false)
  run_step(checkout, dir, publication_env.merge('TAG_OBJECT' => commit), false)

  bin = File.join(dir, 'bin')
  FileUtils.mkdir_p(bin)
  fake_gh = File.join(bin, 'gh')
  File.write(fake_gh, <<~'SH')
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ $1 == api && $2 == graphql ]]; then
      if [[ -n ${FIXTURE_STATE:-} && -f $FIXTURE_STATE ]]; then
        cat "$FIXTURE_STATE"
      else
        printf '%s' "${FIXTURE_RELEASE_ID:-}"
      fi
      exit "${FIXTURE_API_EXIT:-0}"
    fi
    [[ $1 == release && $2 == create && $3 == v0.1.3 ]]
    [[ ! -f $FIXTURE_STATE ]]
    echo created > "$FIXTURE_STATE"
    echo create >> "$FIXTURE_CALLS"
  SH
  FileUtils.chmod(0o700, fake_gh)
  api_env = { 'PATH' => "#{bin}:#{ENV.fetch('PATH')}", 'TAG' => 'v0.1.3', 'GITHUB_REPOSITORY' => 'example/project' }
  existing = step(publish, 'Check for existing release')
  run_step(existing, dir, api_env, true, 'exists' => 'false')
  2.times { run_step(existing, dir, api_env.merge('FIXTURE_RELEASE_ID' => 'existing'), true, 'exists' => 'true') }
  run_step(existing, dir, api_env.merge('FIXTURE_API_EXIT' => '1'), false)
  state = File.join(dir, 'release-state')
  calls = File.join(dir, 'release-calls')
  retry_env = api_env.merge('FIXTURE_STATE' => state, 'FIXTURE_CALLS' => calls)
  File.write(File.join(dir, 'release-title.txt'), "Fixture\n")
  File.write(File.join(dir, 'release-notes.txt'), "Fixture release notes.\n")
  retry_env['RUNNER_TEMP'] = dir
  run_step(existing, dir, retry_env, true, 'exists' => 'false')
  FileUtils.mkdir_p(File.join(dir, 'dist'))
  File.write(File.join(dir, 'dist', 'asset.tar.gz'), 'fixture')
  run_step(step(publish, 'Create GitHub release'), dir, retry_env, true)
  2.times { run_step(existing, dir, retry_env, true, 'exists' => 'true') }
  check(File.read(calls) == "create\n", 'publication retries created a duplicate release')

  File.write(File.join(dir, 'Cargo.toml'), "[workspace.package]\nversion = \"9.9.9\"\n")
  git(dir, 'add', 'Cargo.toml')
  git(dir, 'commit', '-qm', 'Newer workflow revision')
  binary = File.join(dir, 'target', 'release', 'examples')
  FileUtils.mkdir_p(binary)
  File.write(File.join(binary, 'hello_box'), 'fixture binary')
  archive_env = env.merge('RELEASE_COMMIT' => commit, 'GITHUB_SHA' => git(dir, 'rev-parse', 'HEAD'))
  run_step(step(publish, 'Package assets'), dir, archive_env, true)
  source, stderr, status = Open3.capture3('tar', '-xOf', File.join(dir, 'dist', 'lunatui-v0.1.3-source.tar.gz'),
                                       "lunatui-#{env.fetch('TAG').delete_prefix('v')}/Cargo.toml")
  check(status.success?, stderr)
  check(source == "[workspace.package]\nversion = \"0.1.3\"\n", 'source archive used the workflow revision instead of the tag')
end

Dir.mktmpdir('release-metadata-selftest-') do |dir|
  git(dir, 'init', '-q')
  git(dir, 'config', 'user.name', 'release-fixture')
  git(dir, 'config', 'user.email', '322824348+mb2090@users.noreply.github.com')
  git(dir, 'config', 'commit.gpgsign', 'false')
  File.write(File.join(dir, 'CHANGELOG.md'), <<~'TEXT')
    # Changelog

    ## [Unreleased]

    - Unreleased entry must not appear.

    ## [0.1.3] - 2026-10-23

    ### Fixed

    - Tagged release notes.

    ## [0.1.6] - 2026-10-23

    ## [0.1.2] - 2026-10-20

    - Older entry must not appear.
  TEXT
  git(dir, 'add', 'CHANGELOG.md')
  git(dir, 'commit', '-qm', 'Tagged changelog fixture')
  key = File.join(dir, 'signing-key')
  stdout, stderr, status = Open3.capture3('ssh-keygen', '-q', '-t', 'ed25519', '-N', '', '-C', 'release-fixture', '-f', key)
  check(status.success?, "fixture SSH key generation failed: #{stdout}#{stderr}")
  git(dir, 'config', 'gpg.format', 'ssh')
  git(dir, 'config', 'user.signingkey', key)
  signers = File.join(dir, 'allowed-signers')
  File.write(signers, "322824348+mb2090@users.noreply.github.com #{File.read(key + '.pub')}")
  git(dir, 'config', 'gpg.ssh.allowedSignersFile', signers)
  git(dir, 'tag', '-s', 'v0.1.3', '-m', 'Fixture release')
  git(dir, 'tag', '-s', 'v0.1.4', '-m', 'Prose release', '-m', "First paragraph.\n\nSecond paragraph.")
  git(dir, 'tag', '-s', 'v0.1.5', '-m', 'Missing changelog section')
  git(dir, 'tag', '-s', 'v0.1.6', '-m', 'Empty changelog section')
  %w[v0.1.3 v0.1.4].each { |tag| git(dir, 'verify-tag', tag) }
  check(git(dir, 'for-each-ref', '--format=%(body)', 'refs/tags/v0.1.3').include?('BEGIN SSH SIGNATURE'),
        'fixture does not reproduce signed empty-body formatting')

  File.write(File.join(dir, 'CHANGELOG.md'), 'Dirty worktree changelog must not be read.')
  metadata = step(publish, 'Prepare release metadata')
  outputs = {}
  {
    'v0.1.3' => ["Fixture release\n", "### Fixed\n\n- Tagged release notes.\n"],
    'v0.1.4' => ["Prose release\n", "First paragraph.\n\nSecond paragraph.\n"],
    'v0.1.5' => nil,
    'v0.1.6' => nil
  }.each do |tag, expected|
    output = Dir.mktmpdir('notes-', dir)
    env = { 'TAG' => tag, 'RUNNER_TEMP' => output }
    run_step(metadata, dir, env, !expected.nil?)
    if expected
      check(File.read(File.join(output, 'release-title.txt')) == expected[0], 'release title differs')
      check(File.read(File.join(output, 'release-notes.txt')) == expected[1], 'release prose differs')
      outputs[tag] = output
    else
      check(!File.exist?(File.join(output, 'release-notes.txt')), 'empty release prose was written')
    end
  end

  bin = File.join(dir, 'bin')
  FileUtils.mkdir_p(bin)
  FileUtils.mkdir_p(File.join(dir, 'scripts'))
  File.write(File.join(dir, 'scripts', 'check-release-text.sh'), <<~'SH')
    #!/usr/bin/env bash
    set -euo pipefail
    while [[ $# -gt 0 ]]; do
      if [[ $1 == --release-body ]]; then
        printf '%s\n' "$2" > "$RUNNER_TEMP/scanned-notes.txt"
      fi
      shift 2
    done
  SH
  File.write(File.join(bin, 'gh'), <<~'SH')
    #!/usr/bin/env bash
    set -euo pipefail
    [[ $1 == release && $2 == create && $3 == v0.1.4 ]]
    shift 3
    while [[ $# -gt 0 ]]; do
      if [[ $1 == --notes-file ]]; then
        cp "$2" "$RUNNER_TEMP/published-notes.txt"
        exit 0
      fi
      shift
    done
    exit 1
  SH
  FileUtils.chmod(0o700, File.join(bin, 'gh'))
  env = { 'TAG' => 'v0.1.4', 'RUNNER_TEMP' => outputs.fetch('v0.1.4'), 'PATH' => "#{bin}:#{ENV.fetch('PATH')}" }
  run_step(step(publish, 'Scan release text and artifacts'), dir, env, true)
  run_step(step(publish, 'Create GitHub release'), dir, env, true)
  %w[scanned-notes.txt published-notes.txt].each do |file|
    check(File.read(File.join(env.fetch('RUNNER_TEMP'), file)) == "First paragraph.\n\nSecond paragraph.\n",
          'scanned or published release notes differ from prepared prose')
  end
end

gate_at = crates.index { |entry| entry['name'] == 'Verify the tag signature before any credential is used' }
token_at = crates.index { |entry| entry.fetch('env', {}).key?('CARGO_REGISTRY_TOKEN') }
check(gate_at && token_at && gate_at < token_at, 'the registry token is exposed before the signature gate')
check(crates.count { |entry| entry.to_s.include?('CARGO_REGISTRY_TOKEN') } == 1, 'the registry token is used in more than one step')
check(workflow.fetch('jobs').fetch('crates-io').fetch('needs') == 'verify', 'publishing does not wait for tag verification')

publish.drop(1).each do |entry|
  check(entry['if'] == "steps.existing.outputs.exists != 'true'", 'publication step does not skip existing release')
end
check(workflow.fetch('concurrency').fetch('cancel-in-progress') == false, 'release concurrency cancels active publication')
check(step(publish, 'Package assets').include?('"$RELEASE_COMMIT"'), 'source archive is not pinned to verified commit')
check(publish.index { |entry| entry['name'] == 'Prepare release metadata' } <
      publish.index { |entry| entry['name'] == 'Build release binaries' }, 'release notes do not fail before build')
puts 'check-release-workflow-selftest: ok'
