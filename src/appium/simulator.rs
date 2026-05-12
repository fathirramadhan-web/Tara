use crate::appium::{DriverSession, ElementRect};
use crate::error::{TaraError, TaraResult};
use crate::models::{LocatorStrategy, SwipeDirection};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimScreen {
    Login,
    Home,
    WebViewCheckout,
    OrderSuccess,
}

#[derive(Debug, Clone)]
struct SimElement {
    id: String,
    class_name: String,
    resource_id: String,
    content_desc: String,
    text: String,
    bounds: (i32, i32, i32, i32),
    clickable: bool,
    scrollable: bool,
    css_selector: String,
}

#[derive(Debug, Clone)]
pub struct SimState {
    pub screen: SimScreen,
    pub context: String,
    pub email: String,
    pub password: String,
    pub search_query: String,
    pub cart_count: usize,
    pub scroll_offset: i32,
    pub coupon_code: String,
    pub recording: bool,
    pub last_action: String,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            screen: SimScreen::Login,
            context: "NATIVE_APP".into(),
            email: String::new(),
            password: String::new(),
            search_query: String::new(),
            cart_count: 0,
            scroll_offset: 0,
            coupon_code: String::new(),
            recording: false,
            last_action: "Session ready".into(),
        }
    }
}

pub struct VirtualSimulatorSession {
    session_id: String,
    device_udid: String,
    state: Arc<RwLock<SimState>>,
}

impl VirtualSimulatorSession {
    pub fn new(device_udid: String) -> Self {
        Self {
            session_id: format!("sim-{}", Uuid::new_v4()),
            device_udid,
            state: Arc::new(RwLock::new(SimState::default())),
        }
    }

    pub fn shared_state(&self) -> Arc<RwLock<SimState>> {
        self.state.clone()
    }

    fn elements_for_state(state: &SimState) -> Vec<SimElement> {
        let dy = state.scroll_offset;
        match state.screen {
            SimScreen::Login => vec![
                SimElement {
                    id: "sim_title".into(),
                    class_name: "android.widget.TextView".into(),
                    resource_id: "com.tara.shopdemo:id/tv_logo".into(),
                    content_desc: "ShopTara Header".into(),
                    text: "ShopTara Mobile".into(),
                    bounds: (120, 260, 960, 360),
                    clickable: false,
                    scrollable: false,
                    css_selector: "".into(),
                },
                SimElement {
                    id: "sim_email".into(),
                    class_name: "android.widget.EditText".into(),
                    resource_id: "com.tara.shopdemo:id/input_email".into(),
                    content_desc: "Email Input".into(),
                    text: if state.email.is_empty() {
                        "Enter email address".into()
                    } else {
                        state.email.clone()
                    },
                    bounds: (90, 520, 990, 660),
                    clickable: true,
                    scrollable: false,
                    css_selector: "".into(),
                },
                SimElement {
                    id: "sim_password".into(),
                    class_name: "android.widget.EditText".into(),
                    resource_id: "com.tara.shopdemo:id/input_password".into(),
                    content_desc: "Password Input".into(),
                    text: if state.password.is_empty() {
                        "Enter password".into()
                    } else {
                        "*".repeat(state.password.len().min(14))
                    },
                    bounds: (90, 720, 990, 860),
                    clickable: true,
                    scrollable: false,
                    css_selector: "".into(),
                },
                SimElement {
                    id: "sim_signin".into(),
                    class_name: "android.widget.Button".into(),
                    resource_id: "com.tara.shopdemo:id/btn_signin".into(),
                    content_desc: "Sign In Button".into(),
                    text: "Sign In".into(),
                    bounds: (90, 940, 990, 1080),
                    clickable: true,
                    scrollable: false,
                    css_selector: "".into(),
                },
                SimElement {
                    id: "sim_guest".into(),
                    class_name: "android.widget.Button".into(),
                    resource_id: "com.tara.shopdemo:id/btn_guest".into(),
                    content_desc: "Continue as Guest".into(),
                    text: "Continue as Guest".into(),
                    bounds: (90, 1130, 990, 1250),
                    clickable: true,
                    scrollable: false,
                    css_selector: "".into(),
                },
            ],
            SimScreen::Home => {
                let mut els = vec![
                    SimElement {
                        id: "sim_welcome".into(),
                        class_name: "android.widget.TextView".into(),
                        resource_id: "com.tara.shopdemo:id/tv_welcome".into(),
                        content_desc: "Welcome Banner".into(),
                        text: if state.email.is_empty() {
                            "Welcome, Tara QA".into()
                        } else {
                            format!("Welcome, {}", state.email.split('@').next().unwrap_or("User"))
                        },
                        bounds: (60, 160, 780, 250),
                        clickable: false,
                        scrollable: false,
                        css_selector: "".into(),
                    },
                    SimElement {
                        id: "sim_cart_badge".into(),
                        class_name: "android.widget.TextView".into(),
                        resource_id: "com.tara.shopdemo:id/badge_cart".into(),
                        content_desc: "Cart Counter".into(),
                        text: state.cart_count.to_string(),
                        bounds: (870, 160, 1010, 250),
                        clickable: true,
                        scrollable: false,
                        css_selector: "".into(),
                    },
                    SimElement {
                        id: "sim_search".into(),
                        class_name: "android.widget.EditText".into(),
                        resource_id: "com.tara.shopdemo:id/input_search".into(),
                        content_desc: "Search Products".into(),
                        text: if state.search_query.is_empty() {
                            "Search electronics...".into()
                        } else {
                            state.search_query.clone()
                        },
                        bounds: (60, 310, 1020, 440),
                        clickable: true,
                        scrollable: false,
                        css_selector: "".into(),
                    },
                    SimElement {
                        id: "sim_product_1".into(),
                        class_name: "android.view.ViewGroup".into(),
                        resource_id: "com.tara.shopdemo:id/card_product_1".into(),
                        content_desc: "Product Card Mechanical Keyboard".into(),
                        text: if state.search_query.is_empty() {
                            "Mechanical Keyboard Pro - $129".into()
                        } else {
                            format!("{} - Featured Item", state.search_query)
                        },
                        bounds: (60, (510 - dy).max(460), 1020, (820 - dy).max(760)),
                        clickable: true,
                        scrollable: true,
                        css_selector: "".into(),
                    },
                    SimElement {
                        id: "sim_add_cart".into(),
                        class_name: "android.widget.Button".into(),
                        resource_id: "com.tara.shopdemo:id/btn_add_cart".into(),
                        content_desc: "Add To Cart".into(),
                        text: "Add To Cart".into(),
                        bounds: (100, (850 - dy).max(780), 980, (970 - dy).max(900)),
                        clickable: true,
                        scrollable: false,
                        css_selector: "".into(),
                    },
                    SimElement {
                        id: "sim_checkout_btn".into(),
                        class_name: "android.widget.Button".into(),
                        resource_id: "com.tara.shopdemo:id/btn_checkout".into(),
                        content_desc: "Proceed to Checkout".into(),
                        text: "Proceed to Checkout".into(),
                        bounds: (60, 1650, 1020, 1800),
                        clickable: true,
                        scrollable: false,
                        css_selector: "".into(),
                    },
                ];
                if dy > 100 {
                    els.push(SimElement {
                        id: "sim_promo_banner".into(),
                        class_name: "android.widget.TextView".into(),
                        resource_id: "com.tara.shopdemo:id/tv_promo".into(),
                        content_desc: "Flash Sale Banner".into(),
                        text: "Flash Sale 30% Off".into(),
                        bounds: (60, 1040, 1020, 1260),
                        clickable: true,
                        scrollable: false,
                        css_selector: "".into(),
                    });
                }
                els
            }
            SimScreen::WebViewCheckout => vec![
                SimElement {
                    id: "sim_wv_title".into(),
                    class_name: "android.widget.TextView".into(),
                    resource_id: "checkout-title".into(),
                    content_desc: "Checkout Header".into(),
                    text: "Hybrid WebView Checkout".into(),
                    bounds: (80, 180, 1000, 300),
                    clickable: false,
                    scrollable: false,
                    css_selector: "h1.checkout-title".into(),
                },
                SimElement {
                    id: "sim_wv_summary".into(),
                    class_name: "android.widget.TextView".into(),
                    resource_id: "order-summary".into(),
                    content_desc: "Order Summary".into(),
                    text: format!("Items in cart: {}", state.cart_count.max(1)),
                    bounds: (80, 380, 1000, 560),
                    clickable: false,
                    scrollable: false,
                    css_selector: ".order-summary".into(),
                },
                SimElement {
                    id: "sim_wv_coupon".into(),
                    class_name: "android.widget.EditText".into(),
                    resource_id: "coupon-input".into(),
                    content_desc: "Coupon Code".into(),
                    text: if state.coupon_code.is_empty() {
                        "Enter promo code".into()
                    } else {
                        state.coupon_code.clone()
                    },
                    bounds: (80, 620, 1000, 760),
                    clickable: true,
                    scrollable: false,
                    css_selector: "#coupon-input".into(),
                },
                SimElement {
                    id: "sim_wv_pay".into(),
                    class_name: "android.widget.Button".into(),
                    resource_id: "pay-now-btn".into(),
                    content_desc: "Complete Order".into(),
                    text: "Complete Order".into(),
                    bounds: (80, 840, 1000, 980),
                    clickable: true,
                    scrollable: false,
                    css_selector: "button.pay-now".into(),
                },
            ],
            SimScreen::OrderSuccess => vec![
                SimElement {
                    id: "sim_success_msg".into(),
                    class_name: "android.widget.TextView".into(),
                    resource_id: "com.tara.shopdemo:id/tv_order_confirmed".into(),
                    content_desc: "Order Confirmed".into(),
                    text: "Order Confirmed #TARA-2026".into(),
                    bounds: (100, 540, 980, 720),
                    clickable: false,
                    scrollable: false,
                    css_selector: ".order-confirmed".into(),
                },
                SimElement {
                    id: "sim_back_home".into(),
                    class_name: "android.widget.Button".into(),
                    resource_id: "com.tara.shopdemo:id/btn_back_home".into(),
                    content_desc: "Back to Home".into(),
                    text: "Back to Home".into(),
                    bounds: (140, 840, 940, 980),
                    clickable: true,
                    scrollable: false,
                    css_selector: "".into(),
                },
            ],
        }
    }

    fn matches_element(el: &SimElement, strategy: &LocatorStrategy, selector: &str) -> bool {
        match strategy {
            LocatorStrategy::AccessibilityId => el.content_desc == selector,
            LocatorStrategy::Id => {
                el.resource_id == selector
                    || el
                        .resource_id
                        .ends_with(&format!(":id/{selector}"))
            }
            LocatorStrategy::ClassName => el.class_name == selector,
            LocatorStrategy::CssSelector => !el.css_selector.is_empty() && el.css_selector == selector,
            LocatorStrategy::AndroidUiautomator => {
                if let Some(t) = extract_quoted_arg(selector, "text(") {
                    el.text == t
                } else if let Some(c) = extract_quoted_arg(selector, "textContains(") {
                    el.text.contains(&c)
                } else if let Some(d) = extract_quoted_arg(selector, "description(") {
                    el.content_desc == d
                } else if let Some(r) = extract_quoted_arg(selector, "resourceId(") {
                    el.resource_id == r
                } else {
                    false
                }
            }
            LocatorStrategy::Xpath => {
                if selector.contains("@resource-id=") {
                    extract_xpath_attr(selector, "resource-id")
                        .is_some_and(|v| el.resource_id == v)
                } else if selector.contains("@content-desc=") {
                    extract_xpath_attr(selector, "content-desc")
                        .is_some_and(|v| el.content_desc == v)
                } else if selector.contains("@text=") {
                    extract_xpath_attr(selector, "text").is_some_and(|v| el.text == v)
                } else if selector.contains("contains(@text,") {
                    extract_xpath_contains(selector, "@text")
                        .is_some_and(|v| el.text.contains(&v))
                } else {
                    selector.ends_with(&el.class_name)
                }
            }
            LocatorStrategy::RepoRef => false,
        }
    }

    fn render_screen_png(state: &SimState, elements: &[SimElement]) -> Vec<u8> {
        let width: u32 = 540;
        let height: u32 = 960;
        let mut buf = vec![255u8; (width * height * 4) as usize];

        let (bg_r, bg_g, bg_b) = match state.screen {
            SimScreen::Login => (15, 23, 42),
            SimScreen::Home => (248, 250, 252),
            SimScreen::WebViewCheckout => (241, 245, 249),
            SimScreen::OrderSuccess => (236, 253, 245),
        };
        fill_rect(&mut buf, width, height, 0, 0, width as i32, height as i32, [bg_r, bg_g, bg_b, 255]);

        let bar_color = if state.context.starts_with("WEBVIEW") {
            [14, 116, 144, 255]
        } else {
            [30, 41, 59, 255]
        };
        fill_rect(&mut buf, width, height, 0, 0, width as i32, 68, bar_color);
        fill_rect(&mut buf, width, height, 0, 916, width as i32, 960, [15, 23, 42, 255]);
        fill_rect(&mut buf, width, height, 210, 936, 330, 942, [148, 163, 184, 255]);

        for el in elements {
            let x1 = el.bounds.0 / 2;
            let y1 = el.bounds.1 / 2;
            let x2 = el.bounds.2 / 2;
            let y2 = el.bounds.3 / 2;

            let (fill, border) = if el.class_name.contains("Button") {
                if el.id.contains("guest") {
                    ([51, 65, 85, 255], [100, 116, 139, 255])
                } else {
                    ([99, 102, 241, 255], [129, 140, 248, 255])
                }
            } else if el.class_name.contains("EditText") {
                if state.screen == SimScreen::Login {
                    ([30, 41, 59, 255], [71, 85, 105, 255])
                } else {
                    ([255, 255, 255, 255], [203, 213, 225, 255])
                }
            } else if el.id.contains("badge") {
                ([244, 63, 94, 255], [225, 29, 72, 255])
            } else if el.id.contains("product") || el.id.contains("summary") || el.id.contains("promo") {
                ([255, 255, 255, 255], [203, 213, 225, 255])
            } else if state.screen == SimScreen::Login {
                ([30, 41, 59, 255], [51, 65, 85, 255])
            } else {
                ([226, 232, 240, 255], [203, 213, 225, 255])
            };

            fill_rect(&mut buf, width, height, x1, y1, x2, y2, fill);
            draw_border(&mut buf, width, height, x1, y1, x2, y2, border, 2);

            let bar_w = ((el.text.len().min(28) as i32) * 8).min((x2 - x1 - 24).max(12));
            let text_y = (y1 + y2) / 2 - 4;
            let text_color = if el.class_name.contains("Button") || el.id.contains("badge") || state.screen == SimScreen::Login {
                [248, 250, 252, 255]
            } else {
                [30, 41, 59, 255]
            };
            fill_rect(
                &mut buf,
                width,
                height,
                x1 + 14,
                text_y,
                x1 + 14 + bar_w,
                text_y + 8,
                text_color,
            );
        }

        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            if let Ok(mut writer) = encoder.write_header() {
                let _ = writer.write_image_data(&buf);
            }
        }
        png_bytes
    }

    fn build_xml(state: &SimState, elements: &[SimElement]) -> String {
        if state.context.starts_with("WEBVIEW") && state.screen == SimScreen::WebViewCheckout {
            let mut html = String::from(
                "<html><head><title>ShopTara Checkout</title></head><body><div class=\"checkout-container\">\n",
            );
            for el in elements {
                let tag = if el.class_name.contains("Button") {
                    "button"
                } else if el.class_name.contains("EditText") {
                    "input"
                } else {
                    "h1"
                };
                html.push_str(&format!(
                    "  <{tag} id=\"{}\" class=\"{}\" aria-label=\"{}\" data-bounds=\"[{},{}][{},{}]\">{}</{tag}>\n",
                    xml_escape(&el.resource_id),
                    xml_escape(el.css_selector.trim_start_matches('.').trim_start_matches('#')),
                    xml_escape(&el.content_desc),
                    el.bounds.0,
                    el.bounds.1,
                    el.bounds.2,
                    el.bounds.3,
                    xml_escape(&el.text),
                ));
            }
            html.push_str("</div></body></html>");
            return html;
        }

        let mut xml = String::from(
            "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>\n<hierarchy rotation=\"0\">\n  <android.widget.FrameLayout index=\"0\" package=\"com.tara.shopdemo\" class=\"android.widget.FrameLayout\" bounds=\"[0,0][1080,1920]\" clickable=\"false\" enabled=\"true\">\n",
        );
        for (idx, el) in elements.iter().enumerate() {
            xml.push_str(&format!(
                "    <{} index=\"{idx}\" package=\"com.tara.shopdemo\" class=\"{}\" text=\"{}\" resource-id=\"{}\" content-desc=\"{}\" checkable=\"false\" checked=\"false\" clickable=\"{}\" enabled=\"true\" focusable=\"{}\" focused=\"false\" scrollable=\"{}\" bounds=\"[{},{}][{},{}]\" />\n",
                el.class_name,
                el.class_name,
                xml_escape(&el.text),
                xml_escape(&el.resource_id),
                xml_escape(&el.content_desc),
                el.clickable,
                el.clickable,
                el.scrollable,
                el.bounds.0,
                el.bounds.1,
                el.bounds.2,
                el.bounds.3,
            ));
        }
        xml.push_str("  </android.widget.FrameLayout>\n</hierarchy>");
        xml
    }
}

#[async_trait]
impl DriverSession for VirtualSimulatorSession {
    fn session_id(&self) -> &str {
        &self.session_id
    }

    fn device_udid(&self) -> &str {
        &self.device_udid
    }

    async fn find_element(&self, strategy: &LocatorStrategy, selector: &str) -> TaraResult<String> {
        let state = self.state.read().await;
        let els = Self::elements_for_state(&state);
        els.into_iter()
            .find(|el| Self::matches_element(el, strategy, selector))
            .map(|el| el.id)
            .ok_or_else(|| {
                TaraError::WebDriver(format!(
                    "NoSuchElement on VirtualSimulator ({:?}): selector='{selector}' (screen={:?}, context={})",
                    strategy, state.screen, state.context
                ))
            })
    }

    async fn find_elements(
        &self,
        strategy: &LocatorStrategy,
        selector: &str,
    ) -> TaraResult<Vec<String>> {
        let state = self.state.read().await;
        let els = Self::elements_for_state(&state);
        Ok(els
            .into_iter()
            .filter(|el| Self::matches_element(el, strategy, selector))
            .map(|el| el.id)
            .collect())
    }

    async fn click_element(&self, element_id: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        match element_id {
            "sim_signin" | "sim_guest" => {
                state.screen = SimScreen::Home;
                state.scroll_offset = 0;
                state.last_action = "Navigated to Home".into();
            }
            "sim_add_cart" => {
                state.cart_count += 1;
                state.last_action = format!("Cart updated to {}", state.cart_count);
            }
            "sim_checkout_btn" | "sim_cart_badge" => {
                state.screen = SimScreen::WebViewCheckout;
                state.last_action = "Opened Hybrid WebView Checkout".into();
            }
            "sim_wv_pay" => {
                state.screen = SimScreen::OrderSuccess;
                state.context = "NATIVE_APP".into();
                state.last_action = "Completed Order".into();
            }
            "sim_back_home" => {
                state.screen = SimScreen::Home;
                state.cart_count = 0;
                state.last_action = "Returned Home".into();
            }
            _ => {
                state.last_action = format!("Clicked {element_id}");
            }
        }
        Ok(())
    }

    async fn send_keys(&self, element_id: &str, text: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        match element_id {
            "sim_email" => state.email = text.to_string(),
            "sim_password" => state.password = text.to_string(),
            "sim_search" => state.search_query = text.to_string(),
            "sim_wv_coupon" => state.coupon_code = text.to_string(),
            _ => {
                return Err(TaraError::WebDriver(format!(
                    "Element {element_id} is not editable"
                )));
            }
        }
        state.last_action = format!("Typed into {element_id}");
        Ok(())
    }

    async fn clear_element(&self, element_id: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        match element_id {
            "sim_email" => state.email.clear(),
            "sim_password" => state.password.clear(),
            "sim_search" => state.search_query.clear(),
            "sim_wv_coupon" => state.coupon_code.clear(),
            _ => {}
        }
        Ok(())
    }

    async fn get_element_text(&self, element_id: &str) -> TaraResult<String> {
        let state = self.state.read().await;
        Self::elements_for_state(&state)
            .into_iter()
            .find(|e| e.id == element_id)
            .map(|e| e.text)
            .ok_or_else(|| TaraError::WebDriver(format!("Element {element_id} stale or missing")))
    }

    async fn get_element_attribute(
        &self,
        element_id: &str,
        attribute: &str,
    ) -> TaraResult<Option<String>> {
        let state = self.state.read().await;
        let el = Self::elements_for_state(&state)
            .into_iter()
            .find(|e| e.id == element_id)
            .ok_or_else(|| TaraError::WebDriver(format!("Element {element_id} missing")))?;
        let val = match attribute {
            "text" => Some(el.text),
            "resource-id" => Some(el.resource_id),
            "content-desc" => Some(el.content_desc),
            "class" => Some(el.class_name),
            "clickable" => Some(el.clickable.to_string()),
            "enabled" => Some("true".into()),
            _ => None,
        };
        Ok(val)
    }

    async fn is_element_displayed(&self, element_id: &str) -> TaraResult<bool> {
        let state = self.state.read().await;
        Ok(Self::elements_for_state(&state)
            .iter()
            .any(|e| e.id == element_id))
    }

    async fn get_element_rect(&self, element_id: &str) -> TaraResult<ElementRect> {
        let state = self.state.read().await;
        let el = Self::elements_for_state(&state)
            .into_iter()
            .find(|e| e.id == element_id)
            .ok_or_else(|| TaraError::WebDriver(format!("Element {element_id} missing")))?;
        Ok(ElementRect {
            x: el.bounds.0,
            y: el.bounds.1,
            width: el.bounds.2 - el.bounds.0,
            height: el.bounds.3 - el.bounds.1,
        })
    }

    async fn tap_coordinates(&self, x: i32, y: i32) -> TaraResult<()> {
        let hit_id = {
            let state = self.state.read().await;
            Self::elements_for_state(&state)
                .into_iter()
                .rev()
                .find(|el| {
                    x >= el.bounds.0 && x <= el.bounds.2 && y >= el.bounds.1 && y <= el.bounds.3
                })
                .map(|el| el.id)
        };
        if let Some(id) = hit_id {
            self.click_element(&id).await?;
        }
        Ok(())
    }

    async fn double_tap_element(&self, element_id: &str) -> TaraResult<()> {
        self.click_element(element_id).await
    }

    async fn long_press_element(&self, element_id: &str, _duration_ms: u64) -> TaraResult<()> {
        self.click_element(element_id).await
    }

    async fn swipe(
        &self,
        direction: &SwipeDirection,
        percent: f64,
        _duration_ms: u64,
    ) -> TaraResult<()> {
        let mut state = self.state.write().await;
        let delta = (percent * 260.0) as i32;
        match direction {
            SwipeDirection::Up => state.scroll_offset = (state.scroll_offset + delta).min(450),
            SwipeDirection::Down => state.scroll_offset = (state.scroll_offset - delta).max(0),
            SwipeDirection::Left | SwipeDirection::Right => {}
        }
        state.last_action = format!("Swiped {:?}", direction);
        Ok(())
    }

    async fn press_keycode(&self, keycode: i32) -> TaraResult<()> {
        let mut state = self.state.write().await;
        if keycode == 4 {
            state.screen = match state.screen {
                SimScreen::OrderSuccess => SimScreen::WebViewCheckout,
                SimScreen::WebViewCheckout => {
                    state.context = "NATIVE_APP".into();
                    SimScreen::Home
                }
                SimScreen::Home => SimScreen::Login,
                SimScreen::Login => SimScreen::Login,
            };
        }
        state.last_action = format!("Pressed keycode {keycode}");
        Ok(())
    }

    async fn hide_keyboard(&self) -> TaraResult<()> {
        Ok(())
    }

    async fn launch_app(&self, _app_id: Option<&str>) -> TaraResult<()> {
        let mut state = self.state.write().await;
        *state = SimState::default();
        state.last_action = "Launched ShopTara app".into();
        Ok(())
    }

    async fn terminate_app(&self, _app_id: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        state.last_action = "Terminated app".into();
        Ok(())
    }

    async fn background_app(&self, seconds: u64) -> TaraResult<()> {
        tokio::time::sleep(std::time::Duration::from_millis(seconds.min(2) * 150)).await;
        Ok(())
    }

    async fn get_contexts(&self) -> TaraResult<Vec<String>> {
        let state = self.state.read().await;
        if state.screen == SimScreen::WebViewCheckout {
            Ok(vec![
                "NATIVE_APP".into(),
                "WEBVIEW_com.tara.shopdemo".into(),
            ])
        } else {
            Ok(vec!["NATIVE_APP".into()])
        }
    }

    async fn get_current_context(&self) -> TaraResult<String> {
        Ok(self.state.read().await.context.clone())
    }

    async fn switch_context(&self, context_name: &str) -> TaraResult<()> {
        let contexts = self.get_contexts().await?;
        if contexts.iter().any(|c| c == context_name) {
            let mut state = self.state.write().await;
            state.context = context_name.to_string();
            state.last_action = format!("Switched context to {context_name}");
            Ok(())
        } else {
            Err(TaraError::WebDriver(format!(
                "Context '{context_name}' not available. Available: {:?}",
                contexts
            )))
        }
    }

    async fn open_url(&self, url: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        state.screen = SimScreen::WebViewCheckout;
        state.context = "WEBVIEW_com.tara.shopdemo".into();
        state.last_action = format!("Opened URL {url}");
        Ok(())
    }

    async fn deep_link(&self, url: &str, _package_name: &str) -> TaraResult<()> {
        let mut state = self.state.write().await;
        if url.contains("checkout") {
            state.screen = SimScreen::WebViewCheckout;
        } else {
            state.screen = SimScreen::Home;
        }
        state.last_action = format!("Deep linked to {url}");
        Ok(())
    }

    async fn execute_mobile_command(&self, command: &str, _args: Value) -> TaraResult<Value> {
        Ok(Value::String(format!("sim-executed:{command}")))
    }

    async fn page_source(&self) -> TaraResult<String> {
        let state = self.state.read().await;
        let els = Self::elements_for_state(&state);
        Ok(Self::build_xml(&state, &els))
    }

    async fn screenshot_png(&self) -> TaraResult<Vec<u8>> {
        let state = self.state.read().await;
        let els = Self::elements_for_state(&state);
        Ok(Self::render_screen_png(&state, &els))
    }

    async fn window_size(&self) -> TaraResult<(u32, u32)> {
        Ok((1080, 1920))
    }

    async fn start_recording_screen(&self) -> TaraResult<()> {
        self.state.write().await.recording = true;
        Ok(())
    }

    async fn stop_recording_screen(&self) -> TaraResult<Option<Vec<u8>>> {
        self.state.write().await.recording = false;
        Ok(None)
    }

    async fn quit(&self) -> TaraResult<()> {
        Ok(())
    }
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn extract_quoted_arg(s: &str, fn_prefix: &str) -> Option<String> {
    let idx = s.find(fn_prefix)?;
    let rest = &s[idx + fn_prefix.len()..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn extract_xpath_attr(xpath: &str, attr: &str) -> Option<String> {
    let needle = format!("@{attr}=");
    let idx = xpath.find(&needle)?;
    let rest = xpath[idx + needle.len()..].trim_start();
    let quote = rest.chars().next()?;
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn extract_xpath_contains(xpath: &str, attr_ref: &str) -> Option<String> {
    let needle = format!("contains({attr_ref},");
    let idx = xpath.find(&needle)?;
    let rest = xpath[idx + needle.len()..].trim_start();
    let quote = rest.chars().next()?;
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn fill_rect(
    buf: &mut [u8],
    img_w: u32,
    img_h: u32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    rgba: [u8; 4],
) {
    let sx = x1.max(0).min(img_w as i32) as u32;
    let ex = x2.max(0).min(img_w as i32) as u32;
    let sy = y1.max(0).min(img_h as i32) as u32;
    let ey = y2.max(0).min(img_h as i32) as u32;
    for y in sy..ey {
        for x in sx..ex {
            let offset = ((y * img_w + x) * 4) as usize;
            buf[offset..offset + 4].copy_from_slice(&rgba);
        }
    }
}

fn draw_border(
    buf: &mut [u8],
    img_w: u32,
    img_h: u32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    rgba: [u8; 4],
    thickness: i32,
) {
    fill_rect(buf, img_w, img_h, x1, y1, x2, y1 + thickness, rgba);
    fill_rect(buf, img_w, img_h, x1, y2 - thickness, x2, y2, rgba);
    fill_rect(buf, img_w, img_h, x1, y1, x1 + thickness, y2, rgba);
    fill_rect(buf, img_w, img_h, x2 - thickness, y1, x2, y2, rgba);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn simulator_navigates_and_switches_webview_context() {
        let sim = VirtualSimulatorSession::new("virtual-pixel-8".into());
        let email = sim
            .find_element(&LocatorStrategy::Id, "com.tara.shopdemo:id/input_email")
            .await
            .unwrap();
        sim.send_keys(&email, "qa@tara.dev").await.unwrap();
        let btn = sim
            .find_element(&LocatorStrategy::AccessibilityId, "Sign In Button")
            .await
            .unwrap();
        sim.click_element(&btn).await.unwrap();

        let banner = sim
            .find_element(&LocatorStrategy::Id, "com.tara.shopdemo:id/tv_welcome")
            .await
            .unwrap();
        assert!(sim.get_element_text(&banner).await.unwrap().contains("Welcome"));

        let checkout = sim
            .find_element(&LocatorStrategy::AccessibilityId, "Proceed to Checkout")
            .await
            .unwrap();
        sim.click_element(&checkout).await.unwrap();

        sim.switch_context("WEBVIEW_com.tara.shopdemo")
            .await
            .unwrap();
        let h1 = sim
            .find_element(&LocatorStrategy::CssSelector, "h1.checkout-title")
            .await
            .unwrap();
        assert!(sim.get_element_text(&h1).await.unwrap().contains("Checkout"));
        let png_bytes = sim.screenshot_png().await.unwrap();
        assert!(png_bytes.starts_with(b"\x89PNG"));
    }
}
