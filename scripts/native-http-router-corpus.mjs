export function routerCorpus() {
  const lines = [];
  const output = [];
  let index = 0;
  let lookupCases = 0;
  const emit = (source, expected) => { lines.push(source); output.push(...expected.map(String)); };
  const lookup = (router, method, target, status, handler = '', allow = '', path = target.split('?')[0], query = target.includes('?') ? target.slice(target.indexOf('?') + 1) : '', params = {}, error = '') => {
    lookupCases++;
    const name = `routeResult${index++}`;
    emit(`let ${name} = [${router} lookup: ${JSON.stringify(method)} target: ${JSON.stringify(target)}]; println(${name}.status); println(${name}.handler); println(${name}.allow); println(${name}.path); println(${name}.query); println(${name}.hasQuery); println([${name}.params encode]); println(${name}.error);`, [status, handler, allow, path, query, error ? false : target.includes('?'), JSON.stringify(params), error]);
  };
  emit('let routes = HttpRouter routes: 8 target: 128 handler: 32 bytes: 1024;', []);
  const registrations = [['GET', '/', 'health'], ['POST', '/', 'submit'], ['GET', '/items/:id', 'item'], ['PUT', '/items/:id', 'update'], ['HEAD', '/', 'headers'], ['GET', '/items/special', 'special'], ['GET', '/pair/:a/:b', 'pair'], ['OPTIONS', '/items/:id', 'options']];
  for (const [method, path, handler] of registrations) emit(`[routes add: "${method}" path: "${path}" handler: "${handler}"];`, []);
  const rootAllow = 'GET, HEAD, POST, OPTIONS';
  const itemAllow = 'GET, HEAD, PUT, OPTIONS';
  lookup('routes', 'GET', '/', 200, 'health', rootAllow);
  lookup('routes', 'HEAD', '/', 200, 'headers', rootAllow);
  lookup('routes', 'POST', '/', 200, 'submit', rootAllow);
  lookup('routes', 'OPTIONS', '/', 204, '', rootAllow);
  lookup('routes', 'PUT', '/', 405, '', rootAllow);
  lookup('routes', 'PATCH', '/', 405, '', rootAllow);
  lookup('routes', 'DELETE', '/', 405, '', rootAllow);
  lookup('routes', 'GET', '/?a=/x??&b=%20', 200, 'health', rootAllow);
  lookup('routes', 'GET', '/?', 200, 'health', rootAllow);
  lookup('routes', 'GET', '/missing', 404);
  lookup('routes', 'POST', '/missing?q=1', 404);
  lookup('routes', 'TRACE', '/', 501);
  lookup('routes', 'CONNECT', '/', 501);
  lookup('routes', 'get', '/', 501);
  for (const [method, handler, status] of [['GET', 'item', 200], ['HEAD', 'item', 200], ['PUT', 'update', 200], ['POST', '', 405], ['OPTIONS', 'options', 200]]) {
    lookup('routes', method, '/items/x?query=value', status, handler, itemAllow, '/items/x', 'query=value', handler ? { id: 'x' } : {});
  }
  lookup('routes', 'GET', '/items/special', 200, 'item', itemAllow, '/items/special', '', { id: 'special' });
  lookup('routes', 'GET', '/pair/one/two', 200, 'pair', 'GET, HEAD, OPTIONS', '/pair/one/two', '', { a: 'one', b: 'two' });
  for (const target of ['/items/', '/items/x/', '/items/x/y', '/pair/one/', '/pair/one', '//', '/items//x']) lookup('routes', 'GET', target, 404);
  for (const segment of ['a%2Fb', 'a%2fb', '%00', '%2e%2e', '%252f', '%E2%82%AC', '..', 'a:b', 'a+b', "a!$&'()*+,;=@b"]) lookup('routes', 'GET', `/items/${segment}`, 200, 'item', itemAllow, `/items/${segment}`, '', { id: segment });
  const invalid = ['', '*', 'http://x/', 'example.com:80', 'no-slash', '/a#fragment', '/a\\b', '/a|b', '/a%', '/a%0', '/a%gg', '/a?x=%', '/a?x=%2z', '/a\t', '/a ', '/\u00e9'];
  for (const target of invalid) lookup('routes', 'GET', target, 400, '', '', '', '', {}, target.startsWith('/') ? 'invalid request target' : 'unsupported request target form');
  lookup('routes', 'GET', '/', 200, 'health', rootAllow);
  emit('println(routes.error); println(routes.count);', ['', 8]);
  emit('let precedence = HttpRouter routes: 3 target: 64 handler: 32 bytes: 128; [precedence add: "HEAD" path: "/" handler: "explicit"]; [precedence add: "GET" path: "/" handler: "fallback"]; [precedence add: "GET" path: "/literal" handler: "literal"];', []);
  lookup('precedence', 'HEAD', '/', 200, 'explicit', 'GET, HEAD, OPTIONS');
  emit('let snapshot = [routes lookup: "GET" target: "/items/before"]; let afterSnapshot = [routes lookup: "GET" target: "/items/after"]; [afterSnapshot.params setString: "id" value: "mutated"]; println([snapshot.params string: "id"]); println([afterSnapshot.params string: "id"]);', ['before', 'mutated']);
  lookup('routes', 'GET', '/items/fresh', 200, 'item', itemAllow, '/items/fresh', '', { id: 'fresh' });
  emit('let prefixNames = HttpRouter routes: 1 target: 64 handler: 8 bytes: 64; println([prefixNames add: "GET" path: "/:a/:aa" handler: "prefix"]);', ['']);
  lookup('prefixNames', 'GET', '/x/y', 200, 'prefix', 'GET, HEAD, OPTIONS', '/x/y', '', { a: 'x', aa: 'y' });
  const badRegistrations = [
    ['GET', '/:a/:a', 'handler', 'duplicate route parameter'],
    ['GET', '/:', 'handler', 'invalid route parameter'],
    ['GET', '/:a-1', 'handler', 'invalid route parameter'],
    ['GET', '/:a%20', 'handler', 'invalid route parameter'],
    ['GET', '/x?', 'handler', 'route pattern must not contain query'],
    ['GET', '/x?q=1', 'handler', 'route pattern must not contain query'],
    ['TRACE', '/x', 'handler', 'unsupported route method'],
    ['GET', '/x', '', 'invalid route handler'],
    ['GET', '/x', '9name', 'invalid route handler'],
    ['GET', '/x', 'bad.name', 'invalid route handler'],
    ['GET', '/x', 'bad\nname', 'invalid route handler'],
    ['GET', '/x%zz', 'handler', 'invalid request target'],
    ['GET', 'http://x/', 'handler', 'unsupported request target form'],
    ['GET', '/', 'again', 'duplicate route'],
  ];
  for (const [method, path, handler, error] of badRegistrations) {
    const name = `badRouter${index++}`;
    emit(`let ${name} = HttpRouter routes: 3 target: 64 handler: 32 bytes: 128; println([${name} add: "GET" path: "/" handler: "h"]); println([${name} add: ${JSON.stringify(method)} path: ${JSON.stringify(path)} handler: ${JSON.stringify(handler)}]); println(${name}.count); println(${name}.bytes); println([${name} add: "GET" path: "/later" handler: "later"]);`, ['', error, 1, 5, error]);
    lookup(name, 'GET', '/', 500, '', '', '', '', {}, error);
  }
  for (const bytes of [7, 6]) {
    const name = `boundedRouter${index++}`;
    emit(`let ${name} = HttpRouter routes: 1 target: 4 handler: 3 bytes: ${bytes}; println([${name} add: "GET" path: "/" handler: "abc"]); println(${name}.count); println(${name}.bytes);`, bytes === 7 ? ['', 1, 7] : ['route byte budget exceeded', 0, 0]);
    if (bytes === 7) {
      lookup(name, 'GET', '/?ab', 200, 'abc', 'GET, HEAD, OPTIONS');
      lookup(name, 'GET', '/?abc', 400, '', '', '', '', {}, 'request target too large');
      lookup(name, 'GET', '/', 200, 'abc', 'GET, HEAD, OPTIONS');
      emit(`println([${name} add: "POST" path: "/" handler: "abc"]); println(${name}.count); println(${name}.bytes);`, ['route count exceeded', 1, 7]);
    }
  }
  for (const [target, handler, error] of [['/abcd', 'abc', 'request target too large'], ['/', 'abcd', 'route handler too large']]) {
    const name = `sizeRouter${index++}`;
    emit(`let ${name} = HttpRouter routes: 1 target: 4 handler: 3 bytes: 64; println([${name} add: "GET" path: "${target}" handler: "${handler}"]); println(${name}.count); println(${name}.bytes);`, [error, 0, 0]);
  }
  for (const profile of ['routes: 0 target: 4 handler: 3 bytes: 7', 'routes: 1 target: 0 handler: 3 bytes: 7', 'routes: 1 target: 4 handler: 0 bytes: 7', 'routes: 1 target: 4 handler: 3 bytes: 0']) {
    const name = `invalidRouter${index++}`;
    emit(`let ${name} = HttpRouter ${profile}; println([${name} add: "GET" path: "/" handler: "abc"]); println(${name}.count); println(${name}.bytes);`, ['invalid HTTP router profile', 0, 0]);
    lookup(name, 'GET', '/', 500, '', '', '', '', {}, 'invalid HTTP router profile');
  }
  emit('let emptyRouter = HttpRouter routes: 1 target: 4 handler: 3 bytes: 7;', []);
  lookup('emptyRouter', 'GET', '/', 404);
  return { source: lines.join('\n'), output, coverage: { registeredRoutes: registrations.length, lookupCases, invalidTargets: invalid.length, invalidRegistrations: badRegistrations.length, rawEncodedAndReservedParameterCases: 10, invalidProfiles: 4, precedenceAndSnapshotVerified: true, registrationAndTargetBudgetsVerified: true } };
}
