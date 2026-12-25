create table notes (
  id uuid primary key,
  user_id uuid not null default auth.uid() references auth.users,
  data jsonb not null
);
alter table notes enable row level security;
create policy "own notes" on notes for all using (auth.uid() = user_id) with check (auth.uid() = user_id);
