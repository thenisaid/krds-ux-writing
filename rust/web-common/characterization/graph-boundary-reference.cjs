// Verification only: call the untouched original graph constructors.
const {graphScope} = require('./reference.cjs');
function graphBoundary(input) {
  const spec = JSON.parse(input);
  const value = spec.absent ? undefined : spec.value;
  if (spec.colorObject) value.color = {
    valueOf() {return spec.colorObject.primitive},
    toString() {return spec.colorObject.string}
  };
  if (spec.getter) Object.defineProperty(value, spec.getter.key, {
    enumerable:true,
    get() {throw new globalThis[spec.getter.name](spec.getter.message)}
  });
  try {
    return JSON.stringify({value:graphScope[spec.fn](value,spec.index || 0)});
  } catch (error) {
    return JSON.stringify({error:{name:error.name,message:error.message}});
  }
}
module.exports = {graphBoundary};
