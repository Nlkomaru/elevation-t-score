// Hono JSX Scalar API reference page.
export function ScalarPage() {
  return (
    <html lang="ja">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <title>国立大学 標高偏差値 API</title>
      </head>
      <body>
        <noscript>
          <p>
            API specification: <a href="/openapi.json">/openapi.json</a>
          </p>
        </noscript>
        <script id="api-reference" data-url="/openapi.json" />
        <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference@1.86.1" />
      </body>
    </html>
  );
}
