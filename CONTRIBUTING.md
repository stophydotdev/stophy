# Contributing

Bug reports and small fixes are welcome. Open an issue first for anything bigger. To report a security problem, follow [SECURITY.md](./SECURITY.md) instead.

## Make a change

1. Fork the repository and make a branch for one change.
2. Change the code, and add a test for what a user would notice.
3. Run the checks for that folder. [AGENTS.md](./AGENTS.md) lists them.
4. If a published package changed, run `bun run changeset`.
5. Open a pull request. Say what was wrong, what you changed, and how you checked it.

Never commit API keys, customer data or build output.

## Change the SDKs

The TypeScript and Python clients are written by hand and have the same methods. When the API changes:

1. Change the types in `sdk/typescript/src/types.ts` and `sdk/python/src/stophy/types.py`.
2. Change the method in `client.ts`, `client.py` and `client_async.py`. A test fails when one of the three has a method the others don't.
3. Retries live in `transport.ts` and `transport.py`. Never repeat a call that may have been charged.
