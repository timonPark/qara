use std::collections::BTreeSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{ImplItemFn, ItemFn, Signature, TraitItemFn};

/// 소스에서 찾은 함수 하나와 그 길이.
pub struct Function {
    pub name: String,
    /// 선언이 시작하는 줄 번호.
    pub line: usize,
    /// 선언부터 닫는 중괄호까지, 빈 줄과 주석만 있는 줄을 뺀 줄 수.
    pub length: usize,
}

/// 소스에 있는 모든 함수. 함수 안의 함수도 따로 든다.
pub fn functions_in(source: &str) -> syn::Result<Vec<Function>> {
    let mut finder = Finder {
        code_lines: code_lines(source)?,
        functions: Vec::new(),
    };
    finder.visit_file(&syn::parse_file(source)?);
    Ok(finder.functions)
}

/// 소스를 훑으며 함수를 모은다.
struct Finder {
    code_lines: BTreeSet<usize>,
    functions: Vec<Function>,
}

impl Finder {
    /// 선언이 시작하는 줄부터 `end` 까지를 함수 하나로 적는다.
    fn add(&mut self, signature: &Signature, end: Span) {
        let line = signature.span().start().line;
        self.functions.push(Function {
            name: signature.ident.to_string(),
            line,
            length: self.code_lines.range(line..=end.end().line).count(),
        });
    }
}

impl<'ast> Visit<'ast> for Finder {
    fn visit_item_fn(&mut self, function: &'ast ItemFn) {
        self.add(&function.sig, function.block.span());
        visit::visit_item_fn(self, function);
    }

    fn visit_impl_item_fn(&mut self, method: &'ast ImplItemFn) {
        self.add(&method.sig, method.block.span());
        visit::visit_impl_item_fn(self, method);
    }

    fn visit_trait_item_fn(&mut self, method: &'ast TraitItemFn) {
        self.add(&method.sig, method.span());
        visit::visit_trait_item_fn(self, method);
    }
}

/// 코드가 있는 줄의 번호. 빈 줄과 주석만 있는 줄에는 코드가 없다.
fn code_lines(source: &str) -> syn::Result<BTreeSet<usize>> {
    let lines: Vec<&str> = source.lines().collect();
    let is_blank = |line: &usize| lines[line - 1].trim().is_empty();
    let spans = code_spans(source.parse()?, &lines).into_iter();
    let touched = spans.flat_map(|span| span.start().line..=span.end().line);
    Ok(touched.filter(|line| !is_blank(line)).collect())
}

/// 문서 주석이 아닌 토큰마다 자리. 괄호로 묶인 것은 여는 것, 안의 것, 닫는 것으로 나눈다.
fn code_spans(tokens: TokenStream, lines: &[&str]) -> Vec<Span> {
    let code = tokens.into_iter();
    let code = code.filter(|token| !is_doc_comment(token.span(), lines));
    let spans = code.flat_map(|token| match token {
        TokenTree::Group(group) => {
            let edges = [group.span_open(), group.span_close()];
            [code_spans(group.stream(), lines), edges.to_vec()].concat()
        }
        other => vec![other.span()],
    });
    spans.collect()
}

/// 문서 주석인가. 문서 주석은 여느 주석과 달리 토큰이 된다.
fn is_doc_comment(span: Span, lines: &[&str]) -> bool {
    let start = span.start();
    let text: String = lines[start.line - 1].chars().skip(start.column).collect();
    text.starts_with("//") || text.starts_with("/*")
}
