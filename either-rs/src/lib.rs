use proc_macro::{Group, Ident, Punct, TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn either(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut attr = attr
        .into_iter()
        .filter_map(|e| match e {
            TokenTree::Ident(e) => Some(e.to_string()),
            TokenTree::Punct(e) if e.to_string().as_str() != "," => Some(e.to_string()),
            _ => None
        })
        .collect::<Vec<String>>();
    
    attr.dedup_by(|next, prev| {
        if prev == "&" {
            prev.push_str(next); // "&" + "str" -> "&str"
            true                         // drop `next`
        } else {
            false
        }
    });

    let replace_symbol = &attr[0];
    let candidates = &attr[1..];
    let mut functions: Vec<TokenStream> = vec![];
    
    for candidate in candidates {
        let sanitized_candidate = String::from(candidate).replace("&", "ampersand_");
        
        let item = replace_ident(item.clone(), replace_symbol, candidate);
        let item = extend_fn_name(item, &sanitized_candidate);

        functions.push(item.into_iter().collect());
    }

    let functions: TokenStream = functions
        .into_iter()
        .collect();


    functions
}

fn replace_ident(stream: TokenStream, from: &str, to: &str) -> TokenStream {

    let stream = stream
        .into_iter()
        .map(|e| e)
        .collect::<Vec<TokenTree>>();

    let mut new_stream: Vec<TokenTree> = vec![];

    for token in stream {
        match token {
            TokenTree::Ident(e) if e.to_string().as_str() == from => {
                for char in to.chars() { // handle punctuation in the 'to' string
                    if char == '&' {
                        new_stream.push(
                            TokenTree::Punct(
                                Punct::new('&', proc_macro::Spacing::Joint)
                            )
                        );
                    }
                }

                new_stream.push(
                    TokenTree::Ident(
                        Ident::new(&to.replace('&', ""), e.span())
                    )
                );
            },
            TokenTree::Group(e) => {
                new_stream.push(
                    TokenTree::Group(
                        Group::new(e.delimiter(), replace_ident(e.stream(), from, to))
                    )
                );
            }
            t => new_stream.push(t),
        }
    }

    new_stream.into_iter().collect()
}

fn extend_fn_name(stream: TokenStream, extension: &str) -> TokenStream {
    let mut stream = stream
        .into_iter()
        .map(|e| e)
        .collect::<Vec<TokenTree>>();

    for i in 1..stream.len() {
        let (left, right) = stream.split_at_mut(i);
        let prev = &mut left[i - 1];
        let next = &mut right[0];
        
        if  let TokenTree::Ident(_) = prev &&
            prev.to_string().as_str() == "fn" &&
            let TokenTree::Ident(function_name) = next {

            *function_name = Ident::new(format!("{}{}", function_name.to_string(), extension).as_str(), function_name.span())
        }
    }
    stream.into_iter().collect()
}