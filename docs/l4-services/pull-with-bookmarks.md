# Pull With Bookmarks

To store bookmark rows in Django, subclass `AbstractBookmarkRecord` and wire `DjangoBookmarkAdapter`
as described in [binding.md](../../../iopp_django/docs/binding.md).

Example pull flow:

1. Load the bookmark for `(provider, resource, mode)`.
2. Convert it to an inclusive lower bound with `query_lower_bound()`.
3. Walk provider pages with an `iopp.transport` paginator.
4. Apply the batch, then advance the bookmark only after success.
