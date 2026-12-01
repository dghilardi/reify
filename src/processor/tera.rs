use tera::{Context, Tera, to_value};
use crate::processor::context::ReifyContext;
use crate::processor::ReifyProcessor;

pub struct TeraProcessor<'a, Ctx> {
    ctx: &'a Ctx,
}

impl <'a, Ctx> TeraProcessor<'a, Ctx> {
    pub fn new(ctx: &'a Ctx) -> Self {
        Self {
            ctx,
        }
    }
}

impl <'a, Ctx: ReifyContext> ReifyProcessor for TeraProcessor<'a, Ctx> {
    fn render(&self, source: &str) -> anyhow::Result<String> {
        let ctx = Context::from_value(to_value(self.ctx.read_ctx())?)?;
        let result = Tera::one_off(source, &ctx, false)?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct TemplateContext(HashMap<String, String>);

    impl ReifyContext for TemplateContext {
        fn read_ctx(&self) -> &HashMap<String, String> {
            &self.0
        }
    }

    #[test]
    fn renders_existing_tera_json_encode_templates() {
        let context = TemplateContext(HashMap::from([("data".into(), "a\"b".into())]));
        let processor = TeraProcessor::new(&context);

        assert_eq!(
            processor.render("{{ data | json_encode }}").unwrap(),
            r#""a\"b""#
        );
    }
}
