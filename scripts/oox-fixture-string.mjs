// JSON's \b, \f and \uXXXX escapes have different meanings in Objective
// Oxide. Construct those controls at run time, preserving literal backslashes.
export function fixtureString(value) {
  return value.split(/([\x00-\x08\x0b\x0c\x0e-\x1f])/u)
    .map((part, i) => i % 2 ? `String.fromCodepoint(${part.codePointAt(0)})` : JSON.stringify(part))
    .reduce((left, right) => `String.concat(${left}, ${right})`);
}
