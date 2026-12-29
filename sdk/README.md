# Stophy SDKs

Search, read, and act on the web. These are the typed Stophy clients for TypeScript and Python.

| Language                  | Install              | Guide                                        |
| ------------------------- | -------------------- | -------------------------------------------- |
| TypeScript and JavaScript | `npm install stophy` | [packages/typescript](./packages/typescript) |
| Python                    | `pip install stophy` | [packages/python](./packages/python)         |

```ts
import { Stophy } from "stophy";

const page = await new Stophy().scrape("https://example.com");
console.log(page.markdown);
```

Both clients are written by hand and have the same methods. Options and fields keep the names the API uses. They read the key from `STOPHY_API_KEY`, which you get at [stophy.dev/signup](https://stophy.dev/signup).

To change the SDKs, see [CONTRIBUTING.md](./CONTRIBUTING.md).

## License

MIT
