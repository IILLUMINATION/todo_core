//нужно ставить перед структурой чтобы потом можно было принтить её
#[derive(Debug)]
struct Todo {
    is_complete: bool,
    text: String,
}

#[derive(Debug)]
struct Todos {
    todos: Vec<Todo>,
}

impl Todo {
    fn new(text: String) -> Self {
        Self {
            is_complete: false,
            text,
        }
    }
    fn get_text(&self) -> &str {
        &self.text
    }
    fn set_complete(&mut self) {
        self.is_complete = true;
    }
}

impl Todos {
    fn new() -> Self {
        Self { todos: Vec::new() }
    }
    fn add_todo(&mut self, text: String) {
        self.todos.push(Todo::new(text));
    }
    fn get_all(&self) -> &[Todo] {
        &self.todos
    }
    fn complete(&mut self, index: usize) -> Result<(), &str> {
        if let Some(todo) = self.todos.get_mut(index) {
            todo.set_complete();
            Ok(())
        } else {
            Err("Задача с таким номером не найдена")
        }
    }
}

fn main() {
    println!("Ядро инициализированно");
    let mut todos = Todos::new();

    println!("Список todo: {:?}", todos.get_all());

    todos.add_todo(String::from("Купить молоко"));
    todos.add_todo(String::from("Сходить в магазин"));
    println!("Список todo: {:?}", todos.get_all());
    match todos.complete(5) {
        Ok(()) => println!("Задача выполнена"),
        Err(message) => println!("Ошибка: {}", message),
    }
    println!("Список todo: {:?}", todos.get_all());
}
