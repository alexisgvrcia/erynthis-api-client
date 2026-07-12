import { execSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { createInterface } from 'node:readline';

const colors = {
  reset: '\x1b[0m',
  red: '\x1b[31m',
  green: '\x1b[32m',
  yellow: '\x1b[33m',
  cyan: '\x1b[36m',
};

const log = (msg, color = 'reset') => console.log(`${colors[color]}${msg}${colors.reset}`);
const exit = (msg) => { log(msg, 'red'); process.exit(1); };
const exec = (cmd) => {
  try {
    return execSync(cmd, { encoding: 'utf-8', stdio: 'pipe' }).trim();
  } catch (e) {
    throw new Error(`Command failed: ${cmd}`);
  }
};

const getVersion = () => {
  const pkg = JSON.parse(readFileSync('package.json', 'utf-8'));
  return pkg.version;
};

const bumpVersion = (ver, type) => {
  const [major, minor, patch] = ver.split('.').map(Number);
  if (type === 'major') return `${major + 1}.0.0`;
  if (type === 'minor') return `${major}.${minor + 1}.0`;
  if (type === 'patch') return `${major}.${minor}.${patch + 1}`;
  if (/^\d+\.\d+\.\d+$/.test(type)) return type;
  exit(`Invalid bump type: ${type}`);
};

const updateFiles = (ver) => {
  const pkgPath = resolve('package.json');
  const confPath = resolve('src-tauri/tauri.conf.json');
  const cargoPath = resolve('src-tauri/Cargo.toml');

  const pkg = JSON.parse(readFileSync(pkgPath, 'utf-8'));
  pkg.version = ver;
  writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n');

  const conf = JSON.parse(readFileSync(confPath, 'utf-8'));
  conf.version = ver;
  writeFileSync(confPath, JSON.stringify(conf, null, 2) + '\n');

  const cargo = readFileSync(cargoPath, 'utf-8').replace(
    /^(version = )"[^"]+"$/m,
    `$1"${ver}"`,
  );
  writeFileSync(cargoPath, cargo);

  log(`Updated files to v${ver}`, 'green');
};

const getCommits = () => {
  try {
    const lastTag = exec('git describe --tags --abbrev=0');
    return exec(`git log ${lastTag}..HEAD --pretty=format:"- %s"`)
      .split('\n')
      .filter(Boolean);
  } catch {
    return exec('git log --pretty=format:"- %s"').split('\n').filter(Boolean);
  }
};

const updateChangelog = (ver, commits) => {
  const path = resolve('CHANGELOG.md');
  const date = new Date().toISOString().split('T')[0];
  const title = `## v${ver} (${date})`;
  const content = `${title}\n\n${commits.join('\n')}\n\n`;

  let oldContent = '';
  try {
    oldContent = readFileSync(path, 'utf-8');
  } catch { }

  writeFileSync(path, content + oldContent);
  log(`Updated CHANGELOG.md`, 'green');
};

const confirm = (q) => new Promise((resolve) => {
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  rl.question(q, (ans) => { rl.close(); resolve(ans); });
});

(async () => {
  const bumpType = process.argv[2];
  if (!bumpType) exit('Usage: npm run release <patch|minor|major|version>');

  if (exec('git rev-parse --abbrev-ref HEAD') !== 'dev') exit('Must be on dev branch');
  if (exec('git status --porcelain')) exit('Working directory not clean');

  log('Running typecheck...', 'cyan');
  exec('npm run typecheck');
  log('Typecheck passed', 'green');

  const currentVer = getVersion();
  const newVer = bumpVersion(currentVer, bumpType);
  const commits = getCommits();

  log(`Releasing v${newVer} (current: ${currentVer})`, 'cyan');
  log(`\nChanges:\n${commits.join('\n')}\n`, 'cyan');

  if (process.stdin.isTTY) {
    const ans = await confirm('Continue? (y/N): ');
    if (ans.toLowerCase() !== 'y') process.exit(0);
  }

  try {
    // 1. Bump and Commit on Dev
    updateFiles(newVer);
    updateChangelog(newVer, commits);

    exec('git add package.json src-tauri/Cargo.toml src-tauri/tauri.conf.json CHANGELOG.md');
    exec(`git commit -m "chore: release v${newVer}"`);
    log('Bumped version on dev', 'green');

    // 2. Merge to Main
    exec('git checkout main');
    exec('git merge dev');
    log('Merged dev to main', 'green');

    // 3. Tag
    exec(`git tag v${newVer}`);
    log(`Created tag v${newVer}`, 'green');

    // 4. Push Main and Tag
    exec('git push origin main');
    exec(`git push origin v${newVer}`);
    log('Pushed main and tag', 'green');

    // 5. Sync Dev
    exec('git checkout dev');
    exec('git push origin dev');
    log('Pushed dev', 'green');

    log(`\nRelease v${newVer} complete!`, 'cyan');
  } catch (e) {
    exit(e.message);
  }
})();
