use crate::{AppState, Value, default_routes};
use axum::{Router, handler::Handler, routing};
use tokio::net::{TcpListener, ToSocketAddrs};

/// A small Axum app with shared [`AppState`], `GET /health` and a JSON 404.
///
/// Routes follow Axum's syntax and panic on invalid paths or duplicate methods.
/// Use [`Api::into_router`] to add middleware or other HTTP methods.
///
/// ```
/// use api_helper::{Api, AppState, State, json, ok};
///
/// let app = Api::new()
///     .set("name", "MilsiApp")
///     .get("/status", |State(state): State<AppState>| async move {
///         ok(json!({ "application": state.get("name") }))
///     })
///     .into_router();
/// ```
#[must_use]
pub struct Api {
    router: Router<AppState>,
    state: AppState,
}

impl Default for Api {
    fn default() -> Self {
        Self {
            router: default_routes(),
            state: AppState::new(),
        }
    }
}

impl Api {
    /// Create an app with the same default routes as [`crate::api_router`].
    ///
    /// Each app starts with its own empty [`AppState`]. The built-in
    /// `GET /health` route returns `ok` and unknown paths return a JSON 404.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a shared value accessible through `State<AppState>` in any handler.
    ///
    /// Strings, numbers and booleans convert directly to [`Value`]. Use
    /// [`crate::json!`] for arrays and objects. Setting a key twice replaces it.
    ///
    /// ```
    /// use api_helper::{Api, json};
    ///
    /// let app = Api::new()
    ///     .set("name", "MySite")
    ///     .set("features", json!(["search", "export"]));
    /// ```
    pub fn set(self, key: &str, value: impl Into<Value>) -> Self {
        self.state.set(key, value.into());
        self
    }

    /// Register a GET handler or a fixed response such as `ok("hello")`.
    ///
    /// ```
    /// use api_helper::{Api, json, ok};
    ///
    /// let app = Api::new().get("/version", ok(json!({ "version": "1.0" })));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if Axum rejects the path or a GET route already exists at that
    /// path, including the built-in `/health` route.
    pub fn get<H, T: 'static>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState>,
    {
        self.router = self.router.route(path, routing::get(handler));
        self
    }

    /// Register a POST handler.
    ///
    /// A POST route can share a path with a GET route. Send a request with
    /// `Content-Type: application/json` when the handler extracts [`crate::Json`].
    ///
    /// ```
    /// use api_helper::{Api, Json, Value, created};
    ///
    /// let app = Api::new().post("/items", |Json(item): Json<Value>| async move {
    ///     created(item)
    /// });
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if Axum rejects the path or a POST route already exists there.
    pub fn post<H, T: 'static>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, AppState>,
    {
        self.router = self.router.route(path, routing::post(handler));
        self
    }

    /// Return a ready-to-serve Axum router with shared state attached.
    ///
    /// Use this to add routes for other HTTP methods, apply middleware or
    /// serve the app on a listener you already own.
    ///
    /// ```
    /// use api_helper::Api;
    /// use axum::routing::put;
    ///
    /// let router = Api::new()
    ///     .into_router()
    ///     .route("/settings", put(|| async { "updated" }));
    /// ```
    pub fn into_router(self) -> Router {
        self.router.with_state(self.state)
    }

    /// Bind a TCP address and serve the app on the current Tokio runtime.
    ///
    /// ```no_run
    /// # async fn start() -> std::io::Result<()> {
    /// api_helper::Api::new().serve("127.0.0.1:3000").await
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the address cannot be resolved or bound,
    /// for example when another process is already listening on the port.
    pub async fn serve(self, address: impl ToSocketAddrs) -> std::io::Result<()> {
        let listener = TcpListener::bind(address).await?;
        axum::serve(listener, self.into_router()).await
    }
}
