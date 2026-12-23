# Backend review → todo.txt

**Prompt:** "I fixed some of them but not all, write to the todo.txt the rest"

**Done:** After a full backend review (manual read + background code-review), Wesley fixed the
verify 404 docs, email trimming in login, and the unused `Query` import. The remaining findings
were appended to `todo.txt`: four `(A) +bug` items (non-atomic signup and verify writes, missing
migration docs, missing 400 in verify docs) and seven `(B) +feature` items (CORS, email sending,
rate limiting, expired-row cleanup, sqlx offline data, OpenAPI polish, cleanup nits).

No source code was changed.
