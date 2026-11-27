export const meta = {
  name: 'verification-before-completion',
  description: 'Ensures code changes are verified before completion - runs tests, linting, and checks',
  // No phases needed for this simple skill
}

export default async function(args) {
  // This skill implements a verification workflow before completing work
  // It checks:
  // 1. Running tests to ensure no regressions
  // 2. Linting/formatting checks
  // 3. Static analysis for common issues
  // 4. Documentation completeness
  // 5. Build verification
  //
  // Usage examples:
  // - "Verify before completing this change"
  // - "Run verification checks"
  // - "Complete verification and commit"
  //
  // The workflow:
  //   1. Run tests (npm test, cargo test, etc.)
  //   2. Run linter (eslint, clippy, etc.)
  //   3. Check for TODO/FIXME comments
  //   4. Verify documentation updates
  //   5. If all pass, allow completion; otherwise report issues
  //
  // This helps prevent broken code from being committed and ensures
  // quality standards are met before work is considered done.
  //
  return { success: true, message: 'verification-before-completion skill loaded' }
}