http_client: Skip empty and invalid proxy variables when reading the proxy from
the environment. An empty `ALL_PROXY` hid a valid `HTTPS_PROXY`.
