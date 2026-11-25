=== FUN_1400e3060 1400e3060

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e3060(longlong param_1,ulonglong param_2,short param_3)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong lVar5;
  ulonglong uVar6;
  char cVar7;
  SHORT SVar8;
  uint uVar9;
  longlong *plVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong lVar13;
  int *piVar14;
  undefined8 uVar15;
  int iVar16;
  uint uVar17;
  int iVar18;
  int iVar19;
  float fVar20;
  undefined1 auStack_138 [32];
  int local_118;
  undefined4 local_110;
  undefined1 local_108;
  int local_f8 [20];
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  int local_70;
  undefined1 local_68 [20];
  int local_54;
  longlong local_48;
  longlong *plStack_40;
  tagPOINT local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  uVar6 = param_2 >> 2;
  SVar8 = GetKeyState(9);
  iVar19 = (int)param_3 + *(int *)(param_1 + 0x3e0);
  *(int *)(param_1 + 0x3e0) = iVar19;
  if ((((param_2 >> 3 & 1) == 0) && ((uVar6 & 1) == 0)) && (-1 < SVar8)) {
    local_a8 = 0;
    uStack_a0 = 0;
    local_98 = 0;
    uStack_90 = 0;
    local_88 = 0;
    uStack_80 = 0;
    lVar11 = 0;
    local_78 = 0;
    local_70 = 0;
    lVar13 = *(longlong *)(param_1 + 0x110);
    if (((lVar13 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
       (cVar7 = FUN_14001b080(param_1 + 0x108,lVar13,&local_a8), cVar7 != '\0')) {
      iVar16 = 2;
      if (*(longlong *)(param_1 + 0x128) == 0) {
        iVar18 = 1;
      }
      else {
        iVar2 = *(int *)(lVar13 + 0x48);
        if (iVar2 == 1) {
          iVar18 = 2;
        }
        else if (iVar2 == 2) {
          iVar18 = 3;
        }
        else if (iVar2 == 3) {
          iVar18 = 4;
        }
        else if (iVar2 == 4) {
          iVar18 = 5;
        }
        else if (iVar2 == 5) {
          iVar18 = 10;
        }
        else if (iVar2 == 6) {
          iVar18 = 0x14;
        }
        else if (iVar2 == 7) {
          iVar18 = 0x28;
        }
        else if (iVar2 == 8) {
          iVar18 = 0x50;
        }
        else {
          iVar18 = 1;
          if (8 < iVar2) {
            iVar18 = 0xa0;
          }
        }
      }
      iVar18 = (iVar19 * 4) / iVar18;
      if ((*(longlong *)(param_1 + 0x110) == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
        iVar16 = 1;
      }
      else {
        iVar2 = *(int *)(*(longlong *)(param_1 + 0x110) + 0x48);
        if (iVar2 != 1) {
          if (iVar2 == 2) {
            iVar16 = 3;
          }
          else if (iVar2 == 3) {
            iVar16 = 4;
          }
          else if (iVar2 == 4) {
            iVar16 = 5;
          }
          else if (iVar2 == 5) {
            iVar16 = 10;
          }
          else if (iVar2 == 6) {
            iVar16 = 0x14;
          }
          else if (iVar2 == 7) {
            iVar16 = 0x28;
          }
          else if (iVar2 == 8) {
            iVar16 = 0x50;
          }
          else {
            iVar16 = 1;
            if (8 < iVar2) {
              iVar16 = 0xa0;
            }
          }
        }
      }
      iVar16 = iVar16 * iVar18;
      *(int *)(param_1 + 0x3e0) = iVar19 - ((int)(iVar16 + (iVar16 >> 0x1f & 3U)) >> 2);
      iVar18 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) + iVar18;
      if (iVar18 < 1) {
        iVar18 = 0;
      }
      *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) = iVar18;
      FUN_1400f576c(param_1);
      plVar10 = (longlong *)FUN_14010423c();
      if (plVar10 != (longlong *)0x0) {
        lVar11 = (**(code **)(*plVar10 + 0xe8))(plVar10);
      }
      (**(code **)(*(longlong *)(lVar11 + 0x7d20) + 0x748))();
      FUN_1400dd3a0(param_1);
      return 1;
    }
LAB_1400e37b7:
    uVar15 = 1;
  }
  else {
    iVar16 = -iVar19;
    if (-iVar19 < 0) {
      iVar16 = iVar19;
    }
    if (0x77 < iVar16) {
      lVar13 = 0;
      uVar17 = 0;
      *(undefined4 *)(param_1 + 0x3e0) = 0;
      if ((param_2 >> 3 & 1) == 0) {
        if ((uVar6 & 1) == 0) {
          if (SVar8 < 0) {
            local_f8[0] = 0x8019;
            local_f8[1] = 0x801a;
            local_f8[2] = 0x801b;
            local_f8[3] = 0x801d;
            local_f8[4] = 0x801e;
            local_f8[5] = 0x801c;
            local_f8[6] = 0x801f;
            local_f8[7] = 0x8020;
            local_f8[8] = 0x8021;
            local_f8[9] = 0x8022;
            local_f8[10] = 0x8023;
            local_f8[0xb] = 0x8025;
            local_f8[0xc] = 0x8026;
            local_f8[0xd] = 0x8027;
            local_f8[0xe] = 0x8028;
            local_f8[0xf] = 0x8029;
            local_f8[0x10] = 0x802a;
            local_f8[0x11] = 0x802b;
            local_f8[0x12] = 0x8104;
            uVar9 = 0;
            piVar14 = local_f8;
            do {
              if (DAT_1404066c8 == *piVar14) {
                uVar17 = uVar9;
                break;
              }
              uVar9 = uVar9 + 1;
              piVar14 = piVar14 + 1;
            } while (uVar9 < 0x13);
            lVar13 = 0x14;
            if (0 < iVar19) {
              lVar13 = 0x12;
            }
            DAT_1404066c8 = local_f8[(ulonglong)(lVar13 + (int)uVar17) % 0x13];
            return 1;
          }
        }
        else if (-1 < SVar8) {
          piVar14 = &DAT_1403f2698;
          if (iVar19 < 1) {
            do {
              iVar19 = *piVar14;
              if (*piVar14 < DAT_1404066d0) goto LAB_1400e382b;
              piVar14 = piVar14 + 1;
            } while (piVar14 != &DAT_1403f26d4);
            iVar19 = DAT_1403f26d0;
LAB_1400e382b:
            DAT_1404066d0 = iVar19;
          }
          else {
            iVar19 = DAT_1403f2698;
            do {
              iVar16 = *piVar14;
              if (iVar16 <= DAT_1404066d0) break;
              piVar14 = piVar14 + 1;
              iVar19 = iVar16;
            } while (piVar14 != &DAT_1403f26d4);
            DAT_1404066d0 = iVar19;
          }
          plVar10 = (longlong *)FUN_14010423c();
          if (plVar10 != (longlong *)0x0) {
            (**(code **)(*plVar10 + 0xe8))(plVar10);
          }
          CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
          CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
          return 1;
        }
      }
      else if (((uVar6 & 1) == 0) && (-1 < SVar8)) {
        local_48 = 0;
        plStack_40 = (longlong *)0x0;
        if ((undefined8 *)**(longlong **)(param_1 + 0xf8) == (undefined8 *)0x0) {
LAB_1400e352e:
          plVar10 = plStack_40;
LAB_1400e3532:
          local_a8 = 0;
          uStack_a0 = 0;
          local_98 = 0;
          uStack_90 = 0;
          local_88 = 0;
          uStack_80 = 0;
          local_78 = 0;
          local_70 = 0;
          lVar11 = param_1 + 0x108;
          if (((*(longlong *)(param_1 + 0x110) != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
             (cVar7 = FUN_14001b080(lVar11,*(longlong *)(param_1 + 0x110),&local_a8), cVar7 != '\0')
             ) {
            GetCursorPos(&local_38);
            ScreenToClient(*(HWND *)(param_1 + 0x40),&local_38);
            FUN_140010460(lVar11,local_68,(int)((float)local_38.x * *(float *)(param_1 + 0x3d8)),
                          (int)((float)local_38.y * *(float *)(param_1 + 0x3dc)));
            lVar3 = *(longlong *)(param_1 + 0xf8);
            fVar20 = ((float)local_38.y * *(float *)(param_1 + 0x3dc) -
                     (float)*(int *)(lVar3 + 0x24)) / (0.0 - (float)*(int *)(lVar3 + 0x24));
            iVar16 = *(int *)(lVar3 + 0x48);
            iVar18 = -1;
            if (0 < iVar19) {
              iVar18 = 1;
            }
            iVar18 = iVar18 + iVar16;
            iVar19 = 0;
            if (0 < iVar18) {
              iVar19 = iVar18;
            }
            iVar18 = 9;
            if (iVar19 < 9) {
              iVar18 = iVar19;
            }
            *(int *)(lVar3 + 0x48) = iVar18;
            lVar3 = *(longlong *)(param_1 + 0xf8);
            if (*(int *)(lVar3 + 0x48) != iVar16) {
              lVar5 = *(longlong *)(param_1 + 0x110);
              if (((lVar5 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
                 ((cVar7 = FUN_14001b080(lVar11,lVar5,&local_a8), cVar7 != '\0' &&
                  ((0.0 <= fVar20 && (fVar20 <= DAT_140398620)))))) {
                if (*(longlong *)(param_1 + 0x128) == 0) {
                  iVar19 = 1;
                }
                else {
                  iVar16 = *(int *)(lVar5 + 0x48);
                  if (iVar16 == 1) {
                    iVar19 = 2;
                  }
                  else if (iVar16 == 2) {
                    iVar19 = 3;
                  }
                  else if (iVar16 == 3) {
                    iVar19 = 4;
                  }
                  else if (iVar16 == 4) {
                    iVar19 = 5;
                  }
                  else if (iVar16 == 5) {
                    iVar19 = 10;
                  }
                  else if (iVar16 == 6) {
                    iVar19 = 0x14;
                  }
                  else if (iVar16 == 7) {
                    iVar19 = 0x28;
                  }
                  else if (iVar16 == 8) {
                    iVar19 = 0x50;
                  }
                  else {
                    iVar19 = 1;
                    if (8 < iVar16) {
                      iVar19 = 0xa0;
                    }
                  }
                }
                *(int *)(lVar3 + 0x40) =
                     (int)((double)((float)local_54 - (float)local_70 * fVar20) +
                          DAT_140398720 / (double)iVar19);
              }
              FUN_1400f576c(param_1);
              plVar12 = (longlong *)FUN_14010423c();
              if (plVar12 != (longlong *)0x0) {
                lVar13 = (**(code **)(*plVar12 + 0xe8))(plVar12);
              }
              (**(code **)(*(longlong *)(lVar13 + 0x7d20) + 0x748))();
            }
          }
        }
        else {
          iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
          if (iVar16 == 2) {
            lVar3 = **(longlong **)(param_1 + 0xf8);
            local_118 = 0;
            lVar11 = FUN_1402cebe8(*(undefined8 *)(lVar3 + 0x58),0,
                                   &ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniNote::RTTI_Type_Descriptor);
            if (lVar11 == 0) {
              plVar10 = (longlong *)0x0;
              lVar11 = 0;
            }
            else {
              if (*(longlong *)(lVar3 + 0x60) != 0) {
                LOCK();
                piVar14 = (int *)(*(longlong *)(lVar3 + 0x60) + 8);
                *piVar14 = *piVar14 + 1;
                UNLOCK();
              }
              plVar10 = *(longlong **)(lVar3 + 0x60);
            }
            local_48 = lVar11;
            plStack_40 = plVar10;
          }
          else {
            iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
            puVar4 = *(undefined8 **)(param_1 + 0xf8);
            if (iVar16 == 3) {
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertNote::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            else {
              iVar16 = (*(code *)**(undefined8 **)*puVar4)();
              if (iVar16 != 4) goto LAB_1400e352e;
              puVar4 = *(undefined8 **)(param_1 + 0xf8);
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertLongChild::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            if (*(longlong *)(lVar11 + 0x88) != 0) {
              LOCK();
              piVar14 = (int *)(*(longlong *)(lVar11 + 0x88) + 8);
              *piVar14 = *piVar14 + 1;
              UNLOCK();
            }
            plVar10 = *(longlong **)(lVar11 + 0x88);
            lVar11 = *(longlong *)(lVar11 + 0x80);
            local_48 = lVar11;
            plStack_40 = plVar10;
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar1 = plVar12 + 1;
              lVar3 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar14 = (int *)((longlong)plVar12 + 0xc);
                iVar16 = *piVar14;
                *piVar14 = *piVar14 + -1;
                UNLOCK();
                if (iVar16 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
          }
          if (lVar11 == 0) goto LAB_1400e3532;
          local_118 = -1;
          if (0 < iVar19) {
            local_118 = 1;
          }
          local_118 = local_118 + *(int *)(lVar11 + 0x3c);
          iVar19 = 0x10 - local_118;
          if (*(int *)(lVar11 + 0x38) <= 0x10 - local_118) {
            iVar19 = *(int *)(lVar11 + 0x38);
          }
          if (((DAT_1404066da == '\0') || ((*(int *)(lVar11 + 0x24) - 6U & 0xfffffffb) != 0)) ||
             (*(int *)(lVar11 + 0x28) != 1)) {
            local_108 = 1;
          }
          else {
            local_108 = 0;
          }
          local_110 = 0xff000000;
          FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),&local_48,iVar19,0xff000000);
          lVar13 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
          if (*(longlong *)(lVar13 + 0x30) - *(longlong *)(lVar13 + 0x28) >> 4 != 0) {
            FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
          }
          plVar10 = plStack_40;
        }
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar10 + 1;
          lVar13 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar13 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar14 = (int *)((longlong)plVar10 + 0xc);
            iVar19 = *piVar14;
            *piVar14 = *piVar14 + -1;
            UNLOCK();
            if (iVar19 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        goto LAB_1400e37b7;
      }
    }
    uVar15 = FUN_1400f5620(param_1);
  }
  return uVar15;
}


