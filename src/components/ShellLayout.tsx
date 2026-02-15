import { NavLink, Outlet } from "react-router-dom";

const navItems = [
  { to: "/", label: "Accounts" },
  { to: "/add", label: "Add Account" },
  { to: "/settings", label: "Settings" },
];

export function ShellLayout() {
  return (
    <div className="shell">
      <aside className="sidebar">
        <h1 className="brand">LoL Account Manager</h1>
        <nav className="nav-list">
          {navItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.to === "/"}
              className={({ isActive }) => `nav-link${isActive ? " is-active" : ""}`}
            >
              {item.label}
            </NavLink>
          ))}
        </nav>
      </aside>
      <main className="content">
        <Outlet />
      </main>
    </div>
  );
}
