export const meta = {
  name: 'karpathy-guidelines',
  description: 'Implementation guidelines from Andrej Karpathy for clean, maintainable code',
  // No phases needed for this simple skill
}

export default async function(args) {
  // This skill provides coding guidelines inspired by Andrej Karpathy's style
  // https://github.com/karpathy
  //
  // Key principles:
  // - Keep functions small and single-purpose
  // - Use descriptive variable names
  // - Avoid premature optimization
  // - Write code that is easy to read and reason about
  // - Structure code logically, group related functionality
  // - Use clear error handling
  // - Document complex logic with comments
  // - Prefer immutable data structures when possible
  // - Write comprehensive unit tests
  //
  // Common patterns:
  //   // Clear function naming
  //   function calculateTotal(items) { ... }
  //   // Descriptive variable names
  //   const userProfile = await fetchUserProfile(userId)
  //   // Single responsibility
  //   function formatDate(date) { return date.toISOString() }
  //   function validateUser(user) { return {...} }
  //
  // This skill can help review code against these guidelines and
  // suggest improvements for better code quality.
  //
  return { success: true, message: 'karpathy guidelines skill loaded' }
}