use ironwood_ui::prelude::*;

#[derive(Clone, Debug)]
pub struct TodoItem {
    pub id: u32,
    pub text: String,
    pub completed: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Filter {
    All,
    Active,
    Completed,
}

pub fn todo_app(cx: &Cx) -> ViewNode {
    let next_id = cx.signal(1u32);
    let todos = cx.signal(Vec::<TodoItem>::new());
    let input_text = cx.signal(String::new());
    let filter = cx.signal(Filter::All);

    let items_left = cx.memo(move || {
        let t = todos.get();
        let active = t.iter().filter(|i| !i.completed).count();
        format!("{active} item{} left", if active == 1 { "" } else { "s" })
    });

    let add_todo = move || {
        let text = input_text.get();
        if text.trim().is_empty() {
            return;
        }
        let id = next_id.get();
        next_id.update(|n| n + 1);
        todos.update_mut(|t| {
            t.push(TodoItem {
                id,
                text: text.trim().to_string(),
                completed: false,
            });
        });
        input_text.set(String::new());
    };

    // -- Header ----------------------------------------------------------
    let header = cx.h_stack(vec![
        cx.icon("checklist")
            .styled(|s| {
                s.font_size(18.0)
                    .font_weight(500)
                    .width(Val::Px(22.0))
                    .height(Val::Px(22.0))
                    .opacity(0.55)
            }),
        cx.text("Todos")
            .styled(|s| s.font_size(22.0).font_weight(700)),
        cx.spacer(),
        cx.text(items_left)
            .styled(|s| s.font_size(12.0).opacity(0.55)),
    ])
    .styled(|s| s.align_items(Align::Center).gap(8.0));

    // -- Input row -------------------------------------------------------
    let input_row = cx.h_stack(vec![
        cx.icon("plus.circle")
            .styled(|s| {
                s.font_size(16.0)
                    .font_weight(300)
                    .width(Val::Px(20.0))
                    .height(Val::Px(20.0))
                    .opacity(0.25)
            }),
        cx.text_field(input_text, "Add a new todo...")
            .styled(|s| s.font_size(13.0)),
        cx.button("Add", add_todo)
            .styled(|s| s.width(Val::Px(55.0))),
    ])
    .styled(|s| {
        s.align_items(Align::Center)
            .gap(8.0)
            .padding_vertical(6.0)
            .padding_horizontal(12.0)
            .background(Color::rgba(0, 0, 0, 8))
            .border_radius(8.0)
    });

    // -- Todo list -------------------------------------------------------
    let todo_list = cx.for_each(
        move || {
            let f = filter.get();
            let all = todos.get();
            all.into_iter()
                .filter(|item| match f {
                    Filter::All => true,
                    Filter::Active => !item.completed,
                    Filter::Completed => item.completed,
                })
                .collect()
        },
        |item| (item.id, item.completed),
        move |cx, item| {
            let item_id = item.id;
            let completed = item.completed;
            let text = item.text.clone();

            cx.h_stack(vec![
                cx.icon_button(
                    if completed {
                        "checkmark.circle.fill"
                    } else {
                        "circle"
                    },
                    move || {
                        todos.update_mut(|t| {
                            if let Some(todo) = t.iter_mut().find(|i| i.id == item_id) {
                                todo.completed = !todo.completed;
                            }
                        });
                    },
                )
                .styled(move |s| {
                    let s = s
                        .font_size(18.0)
                        .width(Val::Px(22.0))
                        .height(Val::Px(22.0));
                    if completed {
                        s.opacity(0.35)
                    } else {
                        s.opacity(0.55)
                    }
                }),
                cx.text(text.as_str())
                    .styled(move |s| {
                        let s = s.font_size(13.0).flex_grow(1.0);
                        if completed {
                            s.opacity(0.35)
                        } else {
                            s
                        }
                    }),
                cx.spacer(),
                cx.icon_button("xmark.circle", move || {
                    todos.update_mut(|t| t.retain(|i| i.id != item_id));
                })
                .styled(|s| {
                    s.font_size(14.0)
                        .width(Val::Px(18.0))
                        .height(Val::Px(18.0))
                        .opacity(0.25)
                }),
            ])
            .styled(|s| {
                s.align_items(Align::Center)
                    .gap(8.0)
                    .padding_vertical(8.0)
                    .padding_horizontal(12.0)
            })
        },
    )
    .styled(|s| s.gap(0.0));

    let scrollable_list = cx.scroll(todo_list);

    // -- Filter bar ------------------------------------------------------
    let filter_bar = cx.h_stack(vec![
        cx.icon("line.3.horizontal.decrease")
            .styled(|s| {
                s.font_size(11.0)
                    .width(Val::Px(14.0))
                    .height(Val::Px(14.0))
                    .opacity(0.25)
            }),
        cx.button("All", move || filter.set(Filter::All))
            .styled(|s| s.font_size(10.0).width(Val::Px(40.0))),
        cx.button("Active", move || filter.set(Filter::Active))
            .styled(|s| s.font_size(10.0).width(Val::Px(55.0))),
        cx.button("Done", move || filter.set(Filter::Completed))
            .styled(|s| s.font_size(10.0).width(Val::Px(50.0))),
    ])
    .styled(|s| {
        s.align_items(Align::Center)
            .gap(6.0)
            .padding_vertical(4.0)
    });

    // -- Root layout -----------------------------------------------------
    cx.v_stack(vec![
        header,
        cx.divider(),
        input_row,
        cx.divider(),
        scrollable_list,
        cx.divider(),
        filter_bar,
    ])
    .styled(|s| {
        s.padding(20.0)
            .padding_top(48.0)
            .gap(12.0)
            .flex_grow(1.0)
    })
}
