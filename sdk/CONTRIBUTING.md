# Contributing

Thanks for contributing to Stophy.

## Keep the clients in sync with the API

Both clients are small and written by hand. When the API changes:

1. Change the types in `packages/typescript/src/types.ts` and `packages/python/src/stophy/types.py`.
2. Change the method in `client.ts`, `client.py` and `client_async.py`. A test fails when one of the three has a method the others don't.
3. Retries live in `transport.ts` and `transport.py`. Never repeat a call that may have been charged.

`openapi.json` describes the old API. Only the Rust crate `crates/stophy` still reads it.

## Check your change

```bash
bun run check
bun run test
```

`check` runs the linters and the type checkers for both languages. `test` runs both test suites.

## Pull requests

1. Fork the repository and create a branch for one change.
2. Include tests for behavior changes.
3. Never commit API keys, credentials, customer data, or build output.
4. In the pull request, describe the expected behavior, the change, and the commands you ran to check it.

## Issues

Use issues for bugs you can reproduce and for focused feature requests. To report a security problem, follow [SECURITY.md](./SECURITY.md) instead.
